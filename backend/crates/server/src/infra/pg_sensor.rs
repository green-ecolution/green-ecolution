use async_trait::async_trait;
use chrono::{DateTime, NaiveDateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use uuid::Uuid;

use crate::infra::list::{ListSpec, Predicate, SortColumns};
use crate::infra::pg_sensor_model::load_abilities_by_model;
use domain::{
    RepositoryError,
    sensor::{
        AcknowledgementNote, DataHealth, DataQualityAcknowledgement, LastPlausibleValue,
        LorawanCredentials, ReadingQualityIssue, Sensor, SensorDraft, SensorId, SensorReader,
        SensorReadingReader, SensorReadingWriter, SensorSearchQuery, SensorSnapshot, SensorStatus,
        SensorType, SensorView, SensorWriter,
        data::{
            DepthSeries, DepthValue, SensorReading, SensorReadingDraft, SensorReadingSnapshot,
            SensorReadingView, SeriesBucket, SeriesPoint,
        },
        derive_connectivity, derive_data_health,
        repository::NormalizedValue,
        view::{LorawanInfo, SensorModelSummary},
    },
    sensor_model::{AbilityCatalog, AbilityKey, SensorModelAbility},
    shared::{
        pagination::{Page, Pagination, SearchPage},
        provenance::ProviderId,
        string_value::NonEmptyString,
    },
    target::TargetRef,
    uuid_v7_timestamp,
};

pub struct PgSensorRepository {
    pool: PgPool,
    offline_after: chrono::Duration,
    defect_streak: i64,
    /// Keys of the abilities whose uplinks count towards the defect streak.
    streak_abilities: Vec<String>,
    quality_join: String,
    history_join: String,
    status_sql: String,
    data_health_sql: String,
}

/// Window the `implausible_recent` counter on [`SensorView`] covers.
const QUALITY_WINDOW_DAYS: i32 = 7;

/// Newest reading per sensor. Backs both the embedded `latest_reading` and the
/// `last_reading` sort, which is why the list registers it as a filtering join
/// rather than a projection-only one.
const LATEST_READING_JOIN: &str = "LEFT JOIN LATERAL ( \
    SELECT sd.id, sd.updated_at, sd.data \
    FROM sensor_data sd \
    WHERE sd.sensor_id = s.id \
    ORDER BY sd.id DESC \
    LIMIT 1 \
) lr ON true";

/// Acknowledgement watermark. Both quality laterals read it, so it has to be
/// emitted before them whichever group it sits in.
const QUALITY_ACK_JOIN: &str =
    "LEFT JOIN sensor_quality_acknowledgements qa ON qa.sensor_id = s.id";

impl PgSensorRepository {
    pub fn new(
        pool: PgPool,
        offline_after: chrono::Duration,
        defect_streak: usize,
        abilities: &AbilityCatalog,
    ) -> Self {
        let defect_streak = i64::try_from(defect_streak).unwrap_or(i64::MAX);
        let streak_abilities: Vec<String> = abilities
            .defect_streak_abilities()
            .map(|k| k.as_str().to_owned())
            .collect();
        // Ability keys are validated as `[a-z][a-z0-9_]*`, so quoting them
        // into the join text is as safe as the numbers below.
        let streak_ability_array = format!(
            "ARRAY[{}]::text[]",
            streak_abilities
                .iter()
                .map(|k| format!("'{k}'"))
                .collect::<Vec<_>>()
                .join(", ")
        );

        // The quality window, the defect streak and the offline threshold come
        // from configuration and are numbers, not request input, so writing
        // them into the join text is safe. Everything that originates in a
        // request goes through push_bind. Composed once here because the text
        // is the same for every request.
        let quality_join = format!(
            "LEFT JOIN LATERAL ( \
                SELECT COUNT(*) AS implausible_recent \
                FROM sensor_data sdq \
                JOIN sensor_data_ability_values davq ON davq.sensor_data_id = sdq.id \
                WHERE sdq.sensor_id = s.id \
                  AND NOT davq.plausible \
                  AND s.activated_at IS NOT NULL \
                  AND sdq.updated_at > COALESCE(qa.acknowledged_at, '-infinity'::timestamp) \
                  AND sdq.updated_at >= NOW() - make_interval(days => {QUALITY_WINDOW_DAYS}) \
            ) q ON true"
        );
        let history_join = format!(
            "LEFT JOIN LATERAL ( \
                SELECT array_agg(u.unusable ORDER BY u.id DESC) AS recent_unusable \
                FROM ( \
                    SELECT sdh.id, bool_and(NOT davh.plausible) AS unusable \
                    FROM sensor_data sdh \
                    JOIN sensor_data_ability_values davh ON davh.sensor_data_id = sdh.id \
                    JOIN sensor_model_abilities smah ON smah.id = davh.sensor_model_ability_id \
                    JOIN sensor_abilities sah ON sah.id = smah.sensor_ability_id \
                    WHERE sdh.sensor_id = s.id \
                      AND s.activated_at IS NOT NULL \
                      AND sdh.updated_at > COALESCE(qa.acknowledged_at, '-infinity'::timestamp) \
                      AND sah.ability = ANY({streak_ability_array}) \
                    GROUP BY sdh.id \
                    ORDER BY sdh.id DESC \
                    LIMIT {defect_streak} \
                ) u \
            ) h ON true"
        );
        // The SQL twin of `derive_connectivity`. It reads the reading's
        // `updated_at` where the Rust side reads the v7 timestamp off the
        // reading's id. For every row this codebase writes the two name the
        // same instant, because a reading is inserted once and never updated;
        // the exception is a row that predates
        // `20260518090000_migrate_int_ids_to_uuid_v7_from_created_at`, which
        // minted ids from `created_at` but copied `updated_at` verbatim, so a
        // pre-migration row that had been updated carries two different
        // instants.
        //
        // `updated_at` is `timestamp without time zone` holding UTC, so it is
        // lifted into UTC explicitly rather than left to the session timezone,
        // which would otherwise decide what `NOW() - lr.updated_at` means.
        let status_sql = format!(
            "CASE \
                WHEN s.activated_at IS NULL THEN 'prepared' \
                WHEN lr.updated_at IS NOT NULL \
                     AND NOW() - (lr.updated_at AT TIME ZONE 'UTC') \
                         <= make_interval(secs => {}) THEN 'online' \
                ELSE 'offline' END",
            offline_after.num_seconds()
        );
        // The SQL twin of `derive_data_health`. `recent_unusable` is already
        // capped at `defect_streak` by the history join and ordered newest
        // first, so "the streak is unbroken" is "the array is full and holds
        // no usable uplink". A streak of zero never reports suspect, which the
        // Rust side short-circuits the same way.
        let data_health_sql = if defect_streak > 0 {
            format!(
                "CASE WHEN cardinality(h.recent_unusable) >= {defect_streak} \
                      AND true = ALL(h.recent_unusable[1:{defect_streak}]) \
                 THEN 'suspect' ELSE 'ok' END"
            )
        } else {
            "'ok'".to_owned()
        };

        Self {
            pool,
            offline_after,
            defect_streak,
            streak_abilities,
            quality_join,
            history_join,
            status_sql,
            data_health_sql,
        }
    }

    /// The one place a projected row becomes a [`SensorView`]. Both derived
    /// fields — connectivity and data health — are computed here so the three
    /// read paths cannot drift apart.
    fn build_view(
        &self,
        row: SensorViewRow,
        abilities: &HashMap<Uuid, Vec<SensorModelAbility>>,
    ) -> Result<SensorView, RepositoryError> {
        let latest_reading = build_latest_reading(
            &row.id,
            row.last_reading_id,
            row.last_reading_updated_at,
            row.last_reading_data,
        );
        let status = derive_connectivity(
            row.activated_at.map(|t| t.and_utc()),
            latest_reading.as_ref().map(|lr| lr.created_at),
            Utc::now(),
            self.offline_after,
        );

        Ok(SensorView {
            data_health: derive_data_health(
                row.recent_unusable.as_deref().unwrap_or(&[]),
                self.defect_streak as usize,
            ),
            implausible_recent: row.implausible_recent,
            id: row.id,
            created_at: row.created_at.and_utc(),
            updated_at: row.updated_at.and_utc(),
            status,
            sensor_type: row.sensor_type,
            target: build_target(row.target_module, row.target_kind, row.target_id)?,
            target_label: None,
            location: None,
            provider: row.provider.map(ProviderId::reconstitute),
            additional_info: row.additional_info,
            model: SensorModelSummary {
                id: row.model_id,
                name: row.model_name,
                abilities: abilities.get(&row.model_id).cloned().unwrap_or_default(),
            },
            lorawan: build_lorawan_info(
                row.serial_number,
                row.dev_eui,
                row.app_eui,
                row.at_pin,
                row.ota_pin,
                row.config,
            ),
            latest_reading,
            organization_id: row.organization_id,
        })
    }
}

/// Flat row shape behind every `SensorView`. Field names match the aliases in
/// [`SENSOR_COLUMNS`]. The timestamps stay naive because their columns are
/// `timestamp without time zone`; `build_view` is the single place that
/// attaches UTC.
#[derive(sqlx::FromRow)]
struct SensorViewRow {
    id: String,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
    activated_at: Option<NaiveDateTime>,
    sensor_type: SensorType,
    provider: Option<String>,
    additional_info: Option<serde_json::Value>,
    model_id: Uuid,
    model_name: String,
    target_module: Option<String>,
    target_kind: Option<String>,
    target_id: Option<Uuid>,
    serial_number: Option<String>,
    dev_eui: Option<String>,
    app_eui: Option<String>,
    at_pin: Option<String>,
    ota_pin: Option<String>,
    config: Option<serde_json::Value>,
    last_reading_id: Option<Uuid>,
    last_reading_updated_at: Option<NaiveDateTime>,
    last_reading_data: Option<serde_json::Value>,
    organization_id: Uuid,
    implausible_recent: i64,
    recent_unusable: Option<Vec<bool>>,
}

const SENSOR_COLUMNS: &str = "s.id, s.created_at, s.updated_at, s.activated_at, \
    s.type AS sensor_type, s.provider, \
    s.additional_informations AS additional_info, \
    sm.id AS model_id, sm.name AS model_name, \
    sa.module_key AS target_module, sa.target_kind, sa.target_id, \
    sl.serial_number, sl.dev_eui, sl.app_eui, sl.at_pin, sl.ota_pin, sl.config, \
    lr.id AS last_reading_id, lr.updated_at AS last_reading_updated_at, \
    lr.data AS last_reading_data, s.organization_id, \
    q.implausible_recent, h.recent_unusable";

const SENSOR_SORT_COLUMNS: SortColumns = &[
    ("id", &["s.id"]),
    ("last_reading", &["lr.updated_at"]),
    (
        "silent_first",
        &["(lr.updated_at IS NOT NULL)", "lr.updated_at"],
    ),
    ("created_at", &["s.created_at"]),
];

#[async_trait]
impl SensorReader for PgSensorRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn by_id(&self, id: &SensorId) -> Result<Sensor, RepositoryError> {
        let row = sqlx::query!(
            r#"SELECT s.id,
                      s.activated_at,
                      s.type          AS "sensor_type: SensorType",
                      s.model_id,
                      s.provider,
                      s.additional_informations AS "additional_info: serde_json::Value",
                      s.organization_id,
                      sl.serial_number AS "serial_number?",
                      sl.dev_eui       AS "dev_eui?",
                      sl.app_eui       AS "app_eui?",
                      sl.app_key       AS "app_key?",
                      sl.at_pin,
                      sl.ota_pin,
                      sl.config        AS "config: serde_json::Value",
                      qa.acknowledged_at AS "acknowledged_at?",
                      qa.acknowledged_by AS "acknowledged_by?",
                      qa.note            AS "acknowledged_note?",
                      sa.module_key      AS "target_module?",
                      sa.target_kind     AS "target_kind?",
                      sa.target_id       AS "target_id?"
            FROM sensors s
            LEFT JOIN sensor_lorawan sl ON sl.id = s.id
            LEFT JOIN sensor_quality_acknowledgements qa ON qa.sensor_id = s.id
            LEFT JOIN sensor_attachments sa ON sa.sensor_id = s.id
            WHERE s.id = $1"#,
            id.as_str()
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(RepositoryError::NotFound)?;

        let lorawan = build_lorawan(
            row.serial_number,
            row.dev_eui,
            row.app_eui,
            row.app_key,
            row.at_pin,
            row.ota_pin,
            row.config,
        )?;
        Ok(Sensor::reconstitute(SensorSnapshot {
            id: row.id,
            activated_at: row.activated_at.map(|t| t.and_utc()),
            sensor_type: row.sensor_type,
            model_id: row.model_id,
            provider: row.provider,
            additional_info: row.additional_info,
            lorawan,
            organization_id: row.organization_id,
            quality_acknowledged: build_acknowledgement(
                row.acknowledged_at,
                row.acknowledged_by,
                row.acknowledged_note,
            )?,
            target: build_target(row.target_module, row.target_kind, row.target_id)?,
        }))
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn by_target(&self, target: &TargetRef) -> Result<Option<Sensor>, RepositoryError> {
        let id = sqlx::query_scalar!(
            r#"SELECT sensor_id FROM sensor_attachments
            WHERE module_key = $1 AND target_kind = $2 AND target_id = $3"#,
            target.module.as_str(),
            target.kind.as_str(),
            target.id,
        )
        .fetch_optional(&self.pool)
        .await?;
        match id {
            Some(id) => Ok(Some(self.by_id(&SensorId::new(id)?).await?)),
            None => Ok(None),
        }
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn by_ids(&self, ids: &[SensorId]) -> Result<Vec<Sensor>, RepositoryError> {
        let ids: Vec<&str> = ids.iter().map(SensorId::as_str).collect();

        let rows = sqlx::query!(
            r#"SELECT s.id,
                      s.activated_at,
                      s.type          AS "sensor_type: SensorType",
                      s.model_id,
                      s.provider,
                      s.additional_informations AS "additional_info: serde_json::Value",
                      s.organization_id,
                      sl.serial_number AS "serial_number?",
                      sl.dev_eui       AS "dev_eui?",
                      sl.app_eui       AS "app_eui?",
                      sl.app_key       AS "app_key?",
                      sl.at_pin,
                      sl.ota_pin,
                      sl.config        AS "config: serde_json::Value",
                      qa.acknowledged_at AS "acknowledged_at?",
                      qa.acknowledged_by AS "acknowledged_by?",
                      qa.note            AS "acknowledged_note?",
                      sa.module_key      AS "target_module?",
                      sa.target_kind     AS "target_kind?",
                      sa.target_id       AS "target_id?"
            FROM sensors s
            LEFT JOIN sensor_lorawan sl ON sl.id = s.id
            LEFT JOIN sensor_quality_acknowledgements qa ON qa.sensor_id = s.id
            LEFT JOIN sensor_attachments sa ON sa.sensor_id = s.id
            WHERE s.id = ANY($1::text[])"#,
            &ids as &[&str]
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|r| {
                let lorawan = build_lorawan(
                    r.serial_number,
                    r.dev_eui,
                    r.app_eui,
                    r.app_key,
                    r.at_pin,
                    r.ota_pin,
                    r.config,
                )?;
                Ok(Sensor::reconstitute(SensorSnapshot {
                    id: r.id,
                    activated_at: r.activated_at.map(|t| t.and_utc()),
                    sensor_type: r.sensor_type,
                    model_id: r.model_id,
                    provider: r.provider,
                    additional_info: r.additional_info,
                    lorawan,
                    organization_id: r.organization_id,
                    quality_acknowledged: build_acknowledgement(
                        r.acknowledged_at,
                        r.acknowledged_by,
                        r.acknowledged_note,
                    )?,
                    target: build_target(r.target_module, r.target_kind, r.target_id)?,
                }))
            })
            .collect()
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_by_id(&self, id: &SensorId) -> Result<SensorView, RepositoryError> {
        let row = sqlx::query!(
            r#"SELECT s.id, s.created_at, s.updated_at,
                      s.activated_at,
                      s.type          AS "sensor_type: SensorType",
                      s.provider,
                      s.additional_informations AS "additional_info: serde_json::Value",
                      s.organization_id,
                      sm.id           AS model_id,
                      sm.name         AS model_name,
                      sa.module_key   AS "target_module?",
                      sa.target_kind  AS "target_kind?",
                      sa.target_id    AS "target_id?",
                      sl.serial_number AS "serial_number?",
                      sl.dev_eui       AS "dev_eui?",
                      sl.app_eui       AS "app_eui?",
                      sl.at_pin,
                      sl.ota_pin,
                      sl.config        AS "config: serde_json::Value"
            FROM sensors s
            INNER JOIN sensor_models sm ON sm.id = s.model_id
            LEFT JOIN sensor_lorawan sl ON sl.id = s.id
            LEFT JOIN sensor_attachments sa ON sa.sensor_id = s.id
            WHERE s.id = $1"#,
            id.as_str()
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(RepositoryError::NotFound)?;

        let latest_reading = sqlx::query!(
            r#"SELECT id, updated_at, data
            FROM sensor_data WHERE sensor_id = $1
            ORDER BY id DESC LIMIT 1"#,
            id.as_str()
        )
        .fetch_optional(&self.pool)
        .await?;

        // A sensor still in preparation reports nothing: an unplugged probe is
        // the normal case there, not a finding. `cutoff` is the acknowledgement
        // watermark — readings up to it have been reviewed.
        let quality = sqlx::query!(
            r#"WITH scope AS (
                 SELECT s.activated_at IS NOT NULL AS activated,
                        COALESCE(qa.acknowledged_at, '-infinity'::timestamp) AS cutoff
                   FROM sensors s
                   LEFT JOIN sensor_quality_acknowledgements qa ON qa.sensor_id = s.id
                  WHERE s.id = $1
               )
               SELECT
                 (SELECT COUNT(*) FROM sensor_data sdq
                    JOIN sensor_data_ability_values davq ON davq.sensor_data_id = sdq.id
                   WHERE sdq.sensor_id = $1
                     AND NOT davq.plausible
                     AND (SELECT activated FROM scope)
                     AND sdq.updated_at > (SELECT cutoff FROM scope)
                     AND sdq.updated_at >= NOW() - make_interval(days => $2)
                 ) AS "implausible_recent!",
                 (SELECT array_agg(u.unusable ORDER BY u.id DESC)
                    FROM (
                      SELECT sdh.id, bool_and(NOT davh.plausible) AS unusable
                        FROM sensor_data sdh
                        JOIN sensor_data_ability_values davh ON davh.sensor_data_id = sdh.id
                        JOIN sensor_model_abilities smah ON smah.id = davh.sensor_model_ability_id
                        JOIN sensor_abilities sah ON sah.id = smah.sensor_ability_id
                       WHERE sdh.sensor_id = $1
                         AND (SELECT activated FROM scope)
                         AND sdh.updated_at > (SELECT cutoff FROM scope)
                         AND sah.ability = ANY($4::text[])
                       GROUP BY sdh.id
                       ORDER BY sdh.id DESC
                       LIMIT $3
                    ) u
                 ) AS "recent_unusable?: Vec<bool>""#,
            id.as_str(),
            QUALITY_WINDOW_DAYS,
            self.defect_streak,
            &self.streak_abilities,
        )
        .fetch_one(&self.pool)
        .await?;

        let abilities = load_abilities_by_model(&self.pool, &[row.model_id]).await?;

        self.build_view(
            SensorViewRow {
                id: row.id,
                created_at: row.created_at,
                updated_at: row.updated_at,
                activated_at: row.activated_at,
                sensor_type: row.sensor_type,
                provider: row.provider,
                additional_info: row.additional_info,
                model_id: row.model_id,
                model_name: row.model_name,
                target_module: row.target_module,
                target_kind: row.target_kind,
                target_id: row.target_id,
                serial_number: row.serial_number,
                dev_eui: row.dev_eui,
                app_eui: row.app_eui,
                at_pin: row.at_pin,
                ota_pin: row.ota_pin,
                config: row.config,
                last_reading_id: latest_reading.as_ref().map(|r| r.id),
                last_reading_updated_at: latest_reading.as_ref().map(|r| r.updated_at),
                last_reading_data: latest_reading.map(|r| r.data),
                organization_id: row.organization_id,
                implausible_recent: quality.implausible_recent,
                recent_unusable: quality.recent_unusable,
            },
            &abilities,
        )
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_by_ids(&self, ids: &[SensorId]) -> Result<Vec<SensorView>, RepositoryError> {
        let ids: Vec<&str> = ids.iter().map(SensorId::as_str).collect();

        let rows = sqlx::query!(
            r#"SELECT s.id, s.created_at, s.updated_at,
                      s.activated_at,
                      s.type          AS "sensor_type: SensorType",
                      s.provider,
                      s.additional_informations AS "additional_info: serde_json::Value",
                      sm.id           AS model_id,
                      sm.name         AS model_name,
                      sa.module_key   AS "target_module?",
                      sa.target_kind  AS "target_kind?",
                      sa.target_id    AS "target_id?",
                      sl.serial_number AS "serial_number?",
                      sl.dev_eui       AS "dev_eui?",
                      sl.app_eui       AS "app_eui?",
                      sl.at_pin,
                      sl.ota_pin,
                      sl.config        AS "config: serde_json::Value",
                      lr.id            AS "last_reading_id?: Uuid",
                      lr.updated_at    AS "last_reading_updated_at?",
                      lr.data          AS "last_reading_data?",
                      s.organization_id,
                      q.implausible_recent AS "implausible_recent!",
                      h.recent_unusable    AS "recent_unusable?: Vec<bool>"
            FROM sensors s
            INNER JOIN sensor_models sm ON sm.id = s.model_id
            LEFT JOIN sensor_lorawan sl ON sl.id = s.id
            LEFT JOIN sensor_attachments sa ON sa.sensor_id = s.id
            LEFT JOIN sensor_quality_acknowledgements qa ON qa.sensor_id = s.id
            LEFT JOIN LATERAL (
                SELECT sd.id, sd.updated_at, sd.data
                FROM sensor_data sd
                WHERE sd.sensor_id = s.id
                ORDER BY sd.id DESC
                LIMIT 1
            ) lr ON true
            LEFT JOIN LATERAL (
                SELECT COUNT(*) AS implausible_recent
                FROM sensor_data sdq
                JOIN sensor_data_ability_values davq ON davq.sensor_data_id = sdq.id
                WHERE sdq.sensor_id = s.id
                  AND NOT davq.plausible
                  AND s.activated_at IS NOT NULL
                  AND sdq.updated_at > COALESCE(qa.acknowledged_at, '-infinity'::timestamp)
                  AND sdq.updated_at >= NOW() - make_interval(days => $2)
            ) q ON true
            LEFT JOIN LATERAL (
                SELECT array_agg(u.unusable ORDER BY u.id DESC) AS recent_unusable
                FROM (
                    SELECT sdh.id, bool_and(NOT davh.plausible) AS unusable
                    FROM sensor_data sdh
                    JOIN sensor_data_ability_values davh ON davh.sensor_data_id = sdh.id
                    JOIN sensor_model_abilities smah ON smah.id = davh.sensor_model_ability_id
                    JOIN sensor_abilities sah ON sah.id = smah.sensor_ability_id
                    WHERE sdh.sensor_id = s.id
                      AND s.activated_at IS NOT NULL
                      AND sdh.updated_at > COALESCE(qa.acknowledged_at, '-infinity'::timestamp)
                      AND sah.ability = ANY($4::text[])
                    GROUP BY sdh.id
                    ORDER BY sdh.id DESC
                    LIMIT $3
                ) u
            ) h ON true
            WHERE s.id = ANY($1::text[])"#,
            &ids as &[&str],
            QUALITY_WINDOW_DAYS,
            self.defect_streak,
            &self.streak_abilities,
        )
        .fetch_all(&self.pool)
        .await?;

        let model_ids: Vec<Uuid> = rows.iter().map(|r| r.model_id).collect();
        let abilities = load_abilities_by_model(&self.pool, &model_ids).await?;

        rows.into_iter()
            .map(|r| {
                self.build_view(
                    SensorViewRow {
                        id: r.id,
                        created_at: r.created_at,
                        updated_at: r.updated_at,
                        activated_at: r.activated_at,
                        sensor_type: r.sensor_type,
                        provider: r.provider,
                        additional_info: r.additional_info,
                        model_id: r.model_id,
                        model_name: r.model_name,
                        target_module: r.target_module,
                        target_kind: r.target_kind,
                        target_id: r.target_id,
                        serial_number: r.serial_number,
                        dev_eui: r.dev_eui,
                        app_eui: r.app_eui,
                        at_pin: r.at_pin,
                        ota_pin: r.ota_pin,
                        config: r.config,
                        last_reading_id: r.last_reading_id,
                        last_reading_updated_at: r.last_reading_updated_at,
                        last_reading_data: r.last_reading_data,
                        organization_id: r.organization_id,
                        implausible_recent: r.implausible_recent,
                        recent_unusable: r.recent_unusable,
                    },
                    &abilities,
                )
            })
            .collect()
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_search(
        &self,
        query: SensorSearchQuery,
        pagination: Pagination,
    ) -> Result<SearchPage<SensorView>, RepositoryError> {
        let status_texts: Vec<String> = query
            .statuses
            .iter()
            .map(|status| {
                match status {
                    SensorStatus::Prepared => "prepared",
                    SensorStatus::Online => "online",
                    SensorStatus::Offline => "offline",
                }
                .to_owned()
            })
            .collect();
        let health_texts: Vec<String> = query
            .data_health
            .iter()
            .map(|health| {
                match health {
                    DataHealth::Ok => "ok",
                    DataHealth::Suspect => "suspect",
                }
                .to_owned()
            })
            .collect();
        let model_ids: Vec<Uuid> = query.model_ids.iter().map(|id| id.value()).collect();
        let ids: Vec<String> = query.ids.iter().map(|id| id.as_str().to_owned()).collect();

        // `qa` has to precede the two quality laterals, which read its
        // acknowledgement watermark; the builder emits filtering joins before
        // projection joins and each group in order, so this order holds either
        // way. The history lateral is the expensive one, and only the data
        // health filter makes the counts depend on it — without that filter it
        // stays projection-only, so the counts never pay for it.
        let mut spec = ListSpec::new("sensors s", "s.id")
            .join("INNER JOIN sensor_models sm ON sm.id = s.model_id")
            .join(LATEST_READING_JOIN)
            .join("LEFT JOIN sensor_attachments sa ON sa.sensor_id = s.id");
        spec = if health_texts.is_empty() {
            spec.projection_join(QUALITY_ACK_JOIN)
                .projection_join(&self.history_join)
        } else {
            spec.join(QUALITY_ACK_JOIN).join(&self.history_join)
        };

        let page = spec
            .projection_join("LEFT JOIN sensor_lorawan sl ON sl.id = s.id")
            .projection_join(&self.quality_join)
            .scope(Predicate::equals(
                "s.provider",
                query.provider.as_ref().map(|p| p.as_str().to_owned()),
            ))
            .scope(Predicate::any_of_opt(
                "s.organization_id",
                query.visible.into_raw_ids(),
            ))
            .filter(Predicate::text_search(&["s.id", "sm.name"], query.q))
            .filter(Predicate::any_of_expr(
                self.status_sql.clone(),
                status_texts,
            ))
            .filter(Predicate::any_of("s.model_id", model_ids))
            .filter(Predicate::any_of_expr(
                self.data_health_sql.clone(),
                health_texts,
            ))
            .filter(Predicate::is_present("sa.sensor_id", query.attached))
            .filter(Predicate::equals(
                "sa.module_key",
                query.target_module.map(|m| m.to_string()),
            ))
            .filter(Predicate::any_of("s.id", ids))
            .sort(
                query.sort.field.as_sql_key(),
                query.sort.direction.is_descending(),
                SENSOR_SORT_COLUMNS,
            )
            .page(pagination)
            .fetch::<SensorViewRow>(&self.pool, SENSOR_COLUMNS)
            .await?;

        let model_ids: Vec<Uuid> = page.page.items.iter().map(|r| r.model_id).collect();
        let abilities = load_abilities_by_model(&self.pool, &model_ids).await?;

        let items = page
            .page
            .items
            .into_iter()
            .map(|row| self.build_view(row, &abilities))
            .collect::<Result<Vec<_>, RepositoryError>>()?;

        Ok(SearchPage {
            page: Page {
                items,
                total: page.page.total,
            },
            total_unfiltered: page.total_unfiltered,
        })
    }
}

#[async_trait]
impl SensorWriter for PgSensorRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn save_new(&self, draft: SensorDraft) -> Result<Sensor, RepositoryError> {
        let mut tx = self.pool.begin().await?;

        sqlx::query!(
            r#"INSERT INTO sensors (id, type, model_id, provider, additional_informations, organization_id)
            VALUES ($1, $2, $3, $4, $5, $6)"#,
            draft.id.as_str(),
            draft.sensor_type as SensorType,
            draft.model_id.value(),
            draft.provenance.provider().map(|p| p.as_str()),
            draft.provenance.additional_info().cloned(),
            draft.organization_id.value(),
        )
        .execute(&mut *tx)
        .await?;

        let lorawan = &draft.lorawan;
        sqlx::query!(
            r#"INSERT INTO sensor_lorawan
                (id, serial_number, dev_eui, app_eui, app_key, at_pin, ota_pin, config)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
            draft.id.as_str(),
            lorawan.serial_number.as_str(),
            lorawan.dev_eui.as_str(),
            lorawan.app_eui.as_str(),
            secrecy::ExposeSecret::expose_secret(&lorawan.app_key),
            lorawan.at_pin,
            lorawan.ota_pin,
            lorawan.config,
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        self.by_id(&draft.id).await
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn save(&self, sensor: &Sensor) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await?;

        let result = sqlx::query!(
            r#"UPDATE sensors SET
                activated_at = $2,
                provider = $3,
                additional_informations = $4,
                organization_id = $5
            WHERE id = $1"#,
            sensor.id.as_str(),
            sensor.activated_at().map(|t| t.naive_utc()),
            sensor.provenance.provider().map(|p| p.as_str()),
            sensor.provenance.additional_info().cloned(),
            sensor.organization_id().value(),
        )
        .execute(&mut *tx)
        .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }

        // The aggregate only ever moves the watermark forward, so an upsert is
        // enough; there is no path that clears an acknowledgement.
        if let Some(ack) = sensor.quality_acknowledged() {
            sqlx::query!(
                r#"INSERT INTO sensor_quality_acknowledgements
                    (sensor_id, acknowledged_at, acknowledged_by, note)
                VALUES ($1, $2, $3, $4)
                ON CONFLICT (sensor_id) DO UPDATE SET
                    acknowledged_at = EXCLUDED.acknowledged_at,
                    acknowledged_by = EXCLUDED.acknowledged_by,
                    note = EXCLUDED.note"#,
                sensor.id.as_str(),
                ack.at.naive_utc(),
                ack.by,
                ack.note.as_ref().map(|n| n.as_str()),
            )
            .execute(&mut *tx)
            .await?;
        }

        sqlx::query!(
            "DELETE FROM sensor_attachments WHERE sensor_id = $1",
            sensor.id.as_str()
        )
        .execute(&mut *tx)
        .await?;
        if let Some(target) = sensor.target() {
            // A target that already carries another sensor fails the unique
            // constraint and surfaces as `AlreadyExists`.
            sqlx::query!(
                r#"INSERT INTO sensor_attachments (sensor_id, module_key, target_kind, target_id)
                VALUES ($1, $2, $3, $4)"#,
                sensor.id.as_str(),
                target.module.as_str(),
                target.kind.as_str(),
                target.id,
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn delete(&self, id: &SensorId) -> Result<(), RepositoryError> {
        let result = sqlx::query!("DELETE FROM sensors WHERE id = $1", id.as_str())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }

        Ok(())
    }
}

/// Expects the points ordered by depth.
fn group_by_depth(points: impl Iterator<Item = (i32, SeriesPoint)>) -> Vec<DepthSeries> {
    let mut series: Vec<DepthSeries> = Vec::new();
    for (depth_cm, point) in points {
        match series.last_mut() {
            Some(s) if s.depth_cm == depth_cm => s.points.push(point),
            _ => series.push(DepthSeries {
                depth_cm,
                points: vec![point],
            }),
        }
    }
    series
}

#[async_trait]
impl SensorReadingReader for PgSensorRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn history(
        &self,
        sensor_id: &SensorId,
        limit: i64,
    ) -> Result<Vec<SensorReading>, RepositoryError> {
        let snaps = sqlx::query_as!(
            SensorReadingSnapshot,
            r#"SELECT id, sensor_id, data
            FROM sensor_data WHERE sensor_id = $1
            ORDER BY id DESC LIMIT $2"#,
            sensor_id.as_str(),
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(snaps.into_iter().map(SensorReading::reconstitute).collect())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn latest(&self, sensor_id: &SensorId) -> Result<Option<SensorReading>, RepositoryError> {
        let snap = sqlx::query_as!(
            SensorReadingSnapshot,
            r#"SELECT id, sensor_id, data
            FROM sensor_data WHERE sensor_id = $1
            ORDER BY id DESC LIMIT 1"#,
            sensor_id.as_str(),
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(snap.map(SensorReading::reconstitute))
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn last_plausible_values(
        &self,
        sensor_id: &SensorId,
    ) -> Result<Vec<LastPlausibleValue>, RepositoryError> {
        // One newest-first index walk per ability of the sensor's model, which
        // stops at the first plausible value. A DISTINCT ON over the readings
        // would visit the sensor's whole history on every ingest. Starting
        // from the model is exact because a sensor never changes its model.
        let rows = sqlx::query!(
            r#"SELECT sma.id   AS "model_ability_id!",
                      lp.value AS "value!",
                      lp.id    AS "reading_id!"
               FROM sensors s
               JOIN sensor_model_abilities sma ON sma.sensor_model_id = s.model_id
               CROSS JOIN LATERAL (
                   SELECT dav.value, sd.id
                   FROM sensor_data sd
                   JOIN sensor_data_ability_values dav
                     ON dav.sensor_data_id = sd.id
                    AND dav.sensor_model_ability_id = sma.id
                   WHERE sd.sensor_id = s.id
                     AND dav.plausible
                   ORDER BY sd.id DESC
                   LIMIT 1
               ) lp
               WHERE s.id = $1
               ORDER BY sma.id"#,
            sensor_id.as_str(),
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| LastPlausibleValue {
                model_ability_id: r.model_ability_id,
                value: r.value,
                recorded_at: uuid_v7_timestamp(&r.reading_id)
                    .expect("sensor_data.id is minted as uuid v7"),
            })
            .collect())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn quality_issues(
        &self,
        sensor_id: &SensorId,
        limit: i64,
    ) -> Result<Vec<ReadingQualityIssue>, RepositoryError> {
        let rows = sqlx::query!(
            r#"SELECT sd.id              AS "reading_id!",
                      sa.ability         AS "ability!",
                      sma.depth_cm       AS "depth_cm!",
                      dav.value::float8  AS "value!",
                      dav.quality_reason AS "reason!"
               FROM sensor_data sd
               JOIN sensor_data_ability_values dav ON dav.sensor_data_id = sd.id
               JOIN sensor_model_abilities sma ON sma.id = dav.sensor_model_ability_id
               JOIN sensor_abilities sa ON sa.id = sma.sensor_ability_id
               WHERE sd.sensor_id = $1
                 AND NOT dav.plausible
                 AND dav.quality_reason IS NOT NULL
               ORDER BY sd.id DESC
               LIMIT $2"#,
            sensor_id.as_str(),
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|r| {
                Ok(ReadingQualityIssue {
                    recorded_at: uuid_v7_timestamp(&r.reading_id)
                        .expect("sensor_data.id is minted as uuid v7"),
                    ability: r.ability.parse()?,
                    depth_cm: r.depth_cm,
                    value: r.value,
                    reason: r.reason.parse().map_err(
                        |e: domain::sensor::plausibility::UnknownPlausibilityReason| {
                            RepositoryError::DataIntegrity(e.to_string())
                        },
                    )?,
                })
            })
            .collect()
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn latest_values(
        &self,
        sensor_id: &SensorId,
        ability: &AbilityKey,
    ) -> Result<Vec<DepthValue>, RepositoryError> {
        let rows = sqlx::query!(
            r#"SELECT sma.depth_cm AS "depth_cm!",
                      dav.value::float8 AS "value!"
               FROM sensor_data sd
               JOIN sensor_data_ability_values dav ON dav.sensor_data_id = sd.id
               JOIN sensor_model_abilities sma ON sma.id = dav.sensor_model_ability_id
               JOIN sensor_abilities sa ON sa.id = sma.sensor_ability_id
               WHERE sd.sensor_id = $1
                 AND sa.ability = $2
                 AND dav.plausible
                 AND sd.id = (
                     SELECT id FROM sensor_data
                     WHERE sensor_id = $1
                     ORDER BY id DESC LIMIT 1
                 )
               ORDER BY sma.depth_cm"#,
            sensor_id.as_str(),
            ability.as_str(),
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| DepthValue {
                depth_cm: r.depth_cm,
                value: r.value,
            })
            .collect())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn series(
        &self,
        sensor_id: &SensorId,
        ability: &AbilityKey,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, RepositoryError> {
        let bucket_kind = match bucket {
            SeriesBucket::Hour => "hour",
            SeriesBucket::Day => "day",
        };
        let rows = sqlx::query!(
            r#"SELECT sma.depth_cm AS "depth_cm!",
                      date_trunc($4, sd.updated_at) AS "bucket_start!",
                      AVG(dav.value)::float8 AS "mean!",
                      MIN(dav.value)::float8 AS "min!",
                      MAX(dav.value)::float8 AS "max!",
                      COUNT(*) AS "sample_count!"
               FROM sensor_data sd
               JOIN sensor_data_ability_values dav ON dav.sensor_data_id = sd.id
               JOIN sensor_model_abilities sma ON sma.id = dav.sensor_model_ability_id
               JOIN sensor_abilities sa ON sa.id = sma.sensor_ability_id
               WHERE sd.sensor_id = $1
                 AND sa.ability = $5
                 AND dav.plausible
                 AND sd.updated_at >= $2
                 AND sd.updated_at <= $3
               GROUP BY sma.depth_cm, date_trunc($4, sd.updated_at)
               ORDER BY sma.depth_cm, date_trunc($4, sd.updated_at)"#,
            sensor_id.as_str(),
            from.naive_utc(),
            to.naive_utc(),
            bucket_kind,
            ability.as_str(),
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(group_by_depth(rows.into_iter().map(|r| {
            (
                r.depth_cm,
                SeriesPoint {
                    bucket_start: r.bucket_start.and_utc(),
                    mean: r.mean,
                    min: r.min,
                    max: r.max,
                    sample_count: r.sample_count,
                },
            )
        })))
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn pooled_series(
        &self,
        targets: &[TargetRef],
        ability: &AbilityKey,
        accept: RangeInclusive<f64>,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, RepositoryError> {
        if targets.is_empty() {
            return Ok(Vec::new());
        }
        let bucket_kind = match bucket {
            SeriesBucket::Hour => "hour",
            SeriesBucket::Day => "day",
        };
        let modules: Vec<&str> = targets.iter().map(|t| t.module.as_str()).collect();
        let kinds: Vec<&str> = targets.iter().map(|t| t.kind.as_str()).collect();
        let ids: Vec<Uuid> = targets.iter().map(|t| t.id).collect();
        let rows = sqlx::query!(
            r#"SELECT sma.depth_cm AS "depth_cm!",
                      date_trunc($4, sd.updated_at) AS "bucket_start!",
                      AVG(dav.value)::float8 AS "mean!",
                      MIN(dav.value)::float8 AS "min!",
                      MAX(dav.value)::float8 AS "max!",
                      COUNT(*) AS "sample_count!"
               FROM sensor_attachments att
               JOIN sensor_data sd ON sd.sensor_id = att.sensor_id
               JOIN sensor_data_ability_values dav ON dav.sensor_data_id = sd.id
               JOIN sensor_model_abilities sma ON sma.id = dav.sensor_model_ability_id
               JOIN sensor_abilities sa ON sa.id = sma.sensor_ability_id
               WHERE (att.module_key, att.target_kind, att.target_id) IN
                       (SELECT * FROM UNNEST($1::text[], $8::text[], $9::uuid[]))
                 AND sa.ability = $5
                 AND dav.value >= $6::float8::numeric
                 AND dav.value <= $7::float8::numeric
                 AND sd.updated_at >= $2
                 AND sd.updated_at <= $3
               GROUP BY sma.depth_cm, date_trunc($4, sd.updated_at)
               ORDER BY sma.depth_cm, date_trunc($4, sd.updated_at)"#,
            &modules as &[&str],
            from.naive_utc(),
            to.naive_utc(),
            bucket_kind,
            ability.as_str(),
            *accept.start(),
            *accept.end(),
            &kinds as &[&str],
            &ids,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(group_by_depth(rows.into_iter().map(|r| {
            (
                r.depth_cm,
                SeriesPoint {
                    bucket_start: r.bucket_start.and_utc(),
                    mean: r.mean,
                    min: r.min,
                    max: r.max,
                    sample_count: r.sample_count,
                },
            )
        })))
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_history(
        &self,
        sensor_id: &SensorId,
        pagination: Pagination,
        since: Option<DateTime<Utc>>,
        until: Option<DateTime<Utc>>,
    ) -> Result<Page<SensorReadingView>, RepositoryError> {
        let limit = i64::try_from(pagination.limit()).unwrap_or(i64::MAX);
        let offset = i64::try_from(pagination.offset()).unwrap_or(i64::MAX);
        let since = since.map(|t| t.naive_utc());
        let until = until.map(|t| t.naive_utc());

        let total = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "count!: i64" FROM sensor_data
            WHERE sensor_id = $1
              AND ($2::timestamp IS NULL OR updated_at >= $2)
              AND ($3::timestamp IS NULL OR updated_at <= $3)"#,
            sensor_id.as_str(),
            since,
            until,
        )
        .fetch_one(&self.pool)
        .await? as u64;

        let rows = sqlx::query!(
            r#"SELECT id, sensor_id, updated_at, data
            FROM sensor_data
            WHERE sensor_id = $1
              AND ($2::timestamp IS NULL OR updated_at >= $2)
              AND ($3::timestamp IS NULL OR updated_at <= $3)
            ORDER BY id DESC
            LIMIT $4 OFFSET $5"#,
            sensor_id.as_str(),
            since,
            until,
            limit,
            offset,
        )
        .fetch_all(&self.pool)
        .await?;

        let items = rows
            .into_iter()
            .map(|r| SensorReadingView {
                created_at: uuid_v7_timestamp(&r.id).expect("sensor_data.id is minted as uuid v7"),
                id: r.id,
                sensor_id: r.sensor_id,
                updated_at: r.updated_at.and_utc(),
                data: r.data,
            })
            .collect();

        Ok(Page { items, total })
    }
}

#[async_trait]
impl SensorReadingWriter for PgSensorRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn record(&self, draft: SensorReadingDraft) -> Result<(), RepositoryError> {
        let reading_id = Uuid::now_v7();
        sqlx::query!(
            r#"INSERT INTO sensor_data (id, sensor_id, data) VALUES ($1, $2, $3)"#,
            reading_id,
            draft.sensor_id.as_str(),
            draft.data,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn record_with_normalized(
        &self,
        sensor_id: &SensorId,
        raw: serde_json::Value,
        normalized: &[NormalizedValue],
    ) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await?;

        let reading_id = Uuid::now_v7();
        sqlx::query!(
            r#"INSERT INTO sensor_data (id, sensor_id, data) VALUES ($1, $2, $3)"#,
            reading_id,
            sensor_id.as_str(),
            raw,
        )
        .execute(&mut *tx)
        .await?;

        if !normalized.is_empty() {
            let ability_ids: Vec<Uuid> = normalized.iter().map(|n| n.model_ability_id).collect();
            let values: Vec<Decimal> = normalized.iter().map(|n| n.value).collect();
            let plausible: Vec<bool> = normalized.iter().map(|n| n.issue.is_none()).collect();
            let reasons: Vec<Option<String>> = normalized
                .iter()
                .map(|n| n.issue.map(|i| i.reason().to_string()))
                .collect();
            sqlx::query!(
                r#"INSERT INTO sensor_data_ability_values
                    (sensor_data_id, sensor_model_ability_id, value, plausible, quality_reason)
                SELECT $1, ability, val, ok, reason
                FROM UNNEST($2::uuid[], $3::numeric[], $4::bool[], $5::text[])
                     AS t(ability, val, ok, reason)"#,
                reading_id,
                &ability_ids,
                &values as &[Decimal],
                &plausible,
                &reasons as &[Option<String>],
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }
}

/// Builds [`LorawanCredentials`] from the joined row. Returns `Ok(None)` only
/// when the join missed (no `sensor_lorawan` row); otherwise validates the
/// non-empty fields and surfaces a [`RepositoryError::DataIntegrity`] on bad
/// data.
/// Rebuilds the acknowledgement from the joined row. A missing join yields
/// `None`; a half-present row cannot occur because the columns come from one
/// `NOT NULL`-constrained table.
fn build_acknowledgement(
    at: Option<chrono::NaiveDateTime>,
    by: Option<Uuid>,
    note: Option<String>,
) -> Result<Option<DataQualityAcknowledgement>, RepositoryError> {
    let (Some(at), Some(by)) = (at, by) else {
        return Ok(None);
    };
    let note = note.map(AcknowledgementNote::new).transpose()?;
    Ok(Some(DataQualityAcknowledgement {
        at: at.and_utc(),
        by,
        note,
    }))
}

fn build_lorawan(
    serial_number: Option<String>,
    dev_eui: Option<String>,
    app_eui: Option<String>,
    app_key: Option<String>,
    at_pin: Option<String>,
    ota_pin: Option<String>,
    config: Option<serde_json::Value>,
) -> Result<Option<LorawanCredentials>, RepositoryError> {
    let (Some(serial_number), Some(dev_eui), Some(app_eui), Some(app_key)) =
        (serial_number, dev_eui, app_eui, app_key)
    else {
        return Ok(None);
    };
    Ok(Some(LorawanCredentials {
        serial_number: NonEmptyString::reconstitute(serial_number),
        dev_eui: NonEmptyString::reconstitute(dev_eui),
        app_eui: NonEmptyString::reconstitute(app_eui),
        app_key: secrecy::SecretString::from(app_key),
        at_pin,
        ota_pin,
        config,
    }))
}

fn build_lorawan_info(
    serial_number: Option<String>,
    dev_eui: Option<String>,
    app_eui: Option<String>,
    at_pin: Option<String>,
    ota_pin: Option<String>,
    config: Option<serde_json::Value>,
) -> Option<LorawanInfo> {
    let (Some(serial_number), Some(dev_eui), Some(app_eui)) = (serial_number, dev_eui, app_eui)
    else {
        return None;
    };
    Some(LorawanInfo {
        serial_number,
        dev_eui,
        app_eui,
        at_pin,
        ota_pin,
        config,
    })
}

/// Builds the embedded `latest_reading` from a LATERAL-joined newest row.
/// All three columns come from the same `LEFT JOIN LATERAL`, so they are
/// either all present (a reading exists) or all absent.
fn build_latest_reading(
    sensor_id: &str,
    id: Option<Uuid>,
    updated_at: Option<chrono::NaiveDateTime>,
    data: Option<serde_json::Value>,
) -> Option<SensorReadingView> {
    let (Some(id), Some(updated_at), Some(data)) = (id, updated_at, data) else {
        return None;
    };
    Some(SensorReadingView {
        created_at: uuid_v7_timestamp(&id).expect("sensor_data.id is minted as uuid v7"),
        id,
        sensor_id: sensor_id.to_owned(),
        updated_at: updated_at.and_utc(),
        data,
    })
}

fn build_target(
    module: Option<String>,
    kind: Option<String>,
    id: Option<Uuid>,
) -> Result<Option<TargetRef>, RepositoryError> {
    let (Some(module), Some(kind), Some(id)) = (module, kind, id) else {
        return Ok(None);
    };
    Ok(Some(TargetRef::new(&module, &kind, id)?))
}
