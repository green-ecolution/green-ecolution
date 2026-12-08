use async_trait::async_trait;
use bins_domain::bin::Bin;
use domain::{Id, RawId, RepositoryError};
use sqlx::PgPool;
use waste_domain::bin_state::{BinState, BinStateReader, BinStateSnapshot, BinStateWriter};

use crate::dashboard::{FullBin, FullBins, FullRule};

pub struct PgBinStateRepository {
    pool: PgPool,
}

impl PgBinStateRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Which bins a state request asks about.
pub enum StateScope {
    Ids(Vec<uuid::Uuid>),
    Bbox(domain::shared::geo::BoundingBox),
}

pub struct BinStateRow {
    pub organization_id: Id<domain::organization::Organization>,
    pub state: BinState,
}

impl PgBinStateRepository {
    /// One statement for every bin asked about; a bin without a state row comes back as an empty state.
    #[tracing::instrument(level = "trace", skip_all)]
    pub async fn states_in(
        &self,
        orgs: Vec<RawId>,
        scope: StateScope,
    ) -> Result<Vec<BinStateRow>, RepositoryError> {
        let mut qb = sqlx::QueryBuilder::new(
            "SELECT b.id, b.organization_id, s.fill_fraction, s.fill_measured_at, s.last_emptied_at \
             FROM bins b LEFT JOIN waste_bin_states s ON s.bin_id = b.id \
             WHERE b.organization_id = ANY(",
        );
        qb.push_bind(orgs).push(")");
        match scope {
            StateScope::Ids(ids) => {
                qb.push(" AND b.id = ANY(").push_bind(ids).push(")");
            }
            StateScope::Bbox(bbox) => {
                qb.push(" AND b.latitude BETWEEN ")
                    .push_bind(bbox.sw_lat())
                    .push(" AND ")
                    .push_bind(bbox.ne_lat())
                    .push(" AND b.longitude BETWEEN ")
                    .push_bind(bbox.sw_lng())
                    .push(" AND ")
                    .push_bind(bbox.ne_lng());
            }
        }
        type Row = (
            uuid::Uuid,
            uuid::Uuid,
            Option<f64>,
            Option<chrono::DateTime<chrono::Utc>>,
            Option<chrono::DateTime<chrono::Utc>>,
        );
        let rows: Vec<Row> = qb.build_query_as().fetch_all(&self.pool).await?;
        Ok(rows
            .into_iter()
            .map(
                |(bin_id, org, fraction, measured_at, emptied_at)| BinStateRow {
                    organization_id: Id::new(org),
                    state: BinState::reconstitute(BinStateSnapshot {
                        bin_id,
                        fill_fraction: fraction,
                        fill_measured_at: measured_at,
                        last_emptied_at: emptied_at,
                    }),
                },
            )
            .collect())
    }
}

#[async_trait]
impl BinStateReader for PgBinStateRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn by_ids(&self, ids: &[Id<Bin>]) -> Result<Vec<BinState>, RepositoryError> {
        let raw: Vec<RawId> = ids.iter().map(|id| id.value()).collect();
        let rows = sqlx::query_as!(
            BinStateSnapshot,
            r#"SELECT bin_id, fill_fraction, fill_measured_at, last_emptied_at
            FROM waste_bin_states WHERE bin_id = ANY($1)"#,
            &raw,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(BinState::reconstitute).collect())
    }
}

/// Both writes keep only newer values, so a late or replayed write cannot roll back a newer one.
#[async_trait]
impl BinStateWriter for PgBinStateRepository {
    #[tracing::instrument(level = "trace", skip_all, fields(bin.id = %state.bin_id))]
    async fn save_fill_level(&self, state: &BinState) -> Result<(), RepositoryError> {
        let Some(fill) = state.fill() else {
            return Ok(());
        };
        sqlx::query!(
            r#"INSERT INTO waste_bin_states (bin_id, fill_fraction, fill_measured_at)
            VALUES ($1, $2, $3)
            ON CONFLICT (bin_id) DO UPDATE
               SET fill_fraction = EXCLUDED.fill_fraction,
                   fill_measured_at = EXCLUDED.fill_measured_at
             WHERE waste_bin_states.fill_measured_at IS NULL
                OR waste_bin_states.fill_measured_at < EXCLUDED.fill_measured_at"#,
            state.bin_id.value(),
            fill.fraction,
            fill.measured_at,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip_all, fields(bin.id = %state.bin_id))]
    async fn save_emptied(&self, state: &BinState) -> Result<(), RepositoryError> {
        let Some(emptied_at) = state.last_emptied_at() else {
            return Ok(());
        };
        sqlx::query!(
            r#"INSERT INTO waste_bin_states (bin_id, last_emptied_at)
            VALUES ($1, $2)
            ON CONFLICT (bin_id) DO UPDATE
               SET last_emptied_at = EXCLUDED.last_emptied_at
             WHERE waste_bin_states.last_emptied_at IS NULL
                OR waste_bin_states.last_emptied_at < EXCLUDED.last_emptied_at"#,
            state.bin_id.value(),
            emptied_at,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

#[async_trait]
impl FullBins for PgBinStateRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn fullest(
        &self,
        rules: &[FullRule],
        limit: i64,
    ) -> Result<(Vec<FullBin>, i64), RepositoryError> {
        if rules.is_empty() {
            return Ok((Vec::new(), 0));
        }
        let orgs: Vec<RawId> = rules.iter().map(|r| r.organization_id.value()).collect();
        let thresholds: Vec<f64> = rules.iter().map(|r| r.min_fraction).collect();
        let fresh: Vec<_> = rules.iter().map(|r| r.measured_after).collect();
        let rows = sqlx::query!(
            r#"SELECT b.id, b.number, b.organization_id, s.fill_fraction AS "fill_fraction!"
            FROM bins b
            JOIN waste_bin_states s ON s.bin_id = b.id
            JOIN unnest($1::uuid[], $2::float8[], $3::timestamptz[])
                 AS r(organization_id, min_fraction, measured_after)
                 ON r.organization_id = b.organization_id
            WHERE s.fill_fraction >= r.min_fraction
              AND s.fill_measured_at >= r.measured_after
              AND (s.last_emptied_at IS NULL OR s.last_emptied_at <= s.fill_measured_at)
            ORDER BY s.fill_fraction DESC, b.number, b.id
            LIMIT $4"#,
            &orgs,
            &thresholds,
            &fresh,
            limit,
        )
        .fetch_all(&self.pool)
        .await?;
        let total = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "count!"
            FROM bins b
            JOIN waste_bin_states s ON s.bin_id = b.id
            JOIN unnest($1::uuid[], $2::float8[], $3::timestamptz[])
                 AS r(organization_id, min_fraction, measured_after)
                 ON r.organization_id = b.organization_id
            WHERE s.fill_fraction >= r.min_fraction
              AND s.fill_measured_at >= r.measured_after
              AND (s.last_emptied_at IS NULL OR s.last_emptied_at <= s.fill_measured_at)"#,
            &orgs,
            &thresholds,
            &fresh,
        )
        .fetch_one(&self.pool)
        .await?;
        let bins = rows
            .into_iter()
            .map(|row| FullBin {
                id: Id::new(row.id),
                number: row.number,
                organization_id: Id::new(row.organization_id),
                fraction: row.fill_fraction,
            })
            .collect();
        Ok((bins, total))
    }
}
