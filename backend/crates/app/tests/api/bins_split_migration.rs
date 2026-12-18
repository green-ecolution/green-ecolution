use chrono::{DateTime, TimeZone, Utc};
use sqlx::PgPool;
use testkit::{TestApp, spawn_on_history};
use uuid::{Uuid, uuid};

use crate::helpers::BEFORE_BINS_SPLIT;

const ROOT: Uuid = uuid!("01980000-0000-7000-8000-000000000001");
const ON: Uuid = uuid!("01980000-0000-7000-8000-0000000000c1");
const OFF: Uuid = uuid!("01980000-0000-7000-8000-0000000000c2");
const LOCKED: Uuid = uuid!("01980000-0000-7000-8000-0000000000c3");
const UNRELEASED: Uuid = uuid!("01980000-0000-7000-8000-0000000000c4");

const MEASURED: Uuid = uuid!("01980000-0000-7000-8000-0000000000d1");
const EMPTIED: Uuid = uuid!("01980000-0000-7000-8000-0000000000d2");
const BARE: Uuid = uuid!("01980000-0000-7000-8000-0000000000d3");

const PLAN: Uuid = uuid!("01980000-0000-7000-8000-0000000000e1");
const COMMENT: Uuid = uuid!("01980000-0000-7000-8000-0000000000e2");
const SENSOR: &str = "eui-split-1";

fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, hour, 0, 0).unwrap()
}

/// Waste as it was before the split: one bin measured and emptied, one only
/// emptied, one untouched; a sensor and a comment on the measured bin; a
/// planned tour stopping there; tenants with waste on, off and locked.
async fn seed(pool: &PgPool) {
    for (id, name) in [
        (ON, "Mit Abfall"),
        (OFF, "Abfall aus"),
        (LOCKED, "Ohne Abfall"),
        (UNRELEASED, "Abfall nicht freigegeben"),
    ] {
        sqlx::query("INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(ROOT)
            .bind(name)
            .execute(pool)
            .await
            .unwrap();
    }
    sqlx::query("DELETE FROM organization_modules WHERE organization_id = ANY($1)")
        .bind(vec![ON, OFF, LOCKED, UNRELEASED])
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO organization_modules (organization_id, module_key, released, enabled)
         VALUES ($1, 'waste', FALSE, FALSE)",
    )
    .bind(UNRELEASED)
    .execute(pool)
    .await
    .unwrap();
    for (org, enabled) in [(ON, true), (OFF, false)] {
        sqlx::query(
            "INSERT INTO organization_modules (organization_id, module_key, released, enabled)
             VALUES ($1, 'waste', TRUE, $2)",
        )
        .bind(org)
        .bind(enabled)
        .execute(pool)
        .await
        .unwrap();
    }
    for (id, number, fraction, measured, emptied) in [
        (MEASURED, "W-1", Some(0.7), Some(at(9)), Some(at(8))),
        (EMPTIED, "W-2", None, None, Some(at(10))),
        (BARE, "W-3", None, None, None),
    ] {
        sqlx::query(
            "INSERT INTO waste_bins (id, number, latitude, longitude, geometry, volume_liters,
                                     depth_cm, organization_id, provider, fill_fraction,
                                     fill_measured_at, last_emptied_at)
             VALUES ($1, $2, 54.79, 9.44, ST_SetSRID(ST_MakePoint(9.44, 54.79), 4326), 240,
                     100, $3, 'import', $4, $5, $6)",
        )
        .bind(id)
        .bind(number)
        .bind(ON)
        .bind(fraction)
        .bind(measured)
        .bind(emptied)
        .execute(pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO sensors (id, model_id, type, organization_id, activated_at)
         SELECT $1, id, 'lorawan', $2, now() FROM sensor_models WHERE name = 'GE Distance (simuliert)'",
    )
    .bind(SENSOR)
    .bind(ON)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sensor_attachments (sensor_id, module_key, target_kind, target_id)
         VALUES ($1, 'waste', 'bin', $2)",
    )
    .bind(SENSOR)
    .bind(MEASURED)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO comments (id, subject_type, subject_id, author_id, body, target_module, target_kind)
         VALUES ($1, 'target', $2, $3, 'Deckel klemmt', 'waste', 'bin')",
    )
    .bind(COMMENT)
    .bind(MEASURED)
    .bind(Uuid::now_v7())
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO operation_plans (id, date, description, organization_id, module_key)
         VALUES ($1, '2026-12-02', 'Leerung', $2, 'waste')",
    )
    .bind(PLAN)
    .bind(ON)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO operation_plan_stops (plan_id, stop_id) VALUES ($1, $2)")
        .bind(PLAN)
        .bind(MEASURED)
        .execute(pool)
        .await
        .unwrap();
}

async fn split_app() -> TestApp {
    spawn_on_history(
        app::modules::registered(),
        &app::history::ARCHIVE,
        BEFORE_BINS_SPLIT,
        seed,
    )
    .await
}

type StateRow = (
    Uuid,
    Option<f64>,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
);

#[tokio::test]
async fn every_bin_measurement_and_emptying_survives() {
    let app = split_app().await;

    let bins: Vec<(Uuid, String, f64, i32, Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, number, volume_liters, depth_cm, organization_id, provider
         FROM bins ORDER BY number",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(
        bins,
        [
            (
                MEASURED,
                "W-1".into(),
                240.0,
                100,
                ON,
                Some("import".into())
            ),
            (EMPTIED, "W-2".into(), 240.0, 100, ON, Some("import".into())),
            (BARE, "W-3".into(), 240.0, 100, ON, Some("import".into())),
        ]
    );

    let states: Vec<StateRow> = sqlx::query_as(
        "SELECT bin_id, fill_fraction, fill_measured_at, last_emptied_at
         FROM waste_bin_states ORDER BY bin_id",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(
        states,
        [
            (MEASURED, Some(0.7), Some(at(9)), Some(at(8))),
            (EMPTIED, None, None, Some(at(10))),
        ]
    );
}

#[tokio::test]
async fn a_bin_without_state_gets_no_state_row() {
    let app = split_app().await;

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM waste_bin_states WHERE bin_id = $1")
        .bind(BARE)
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    let old_table: Option<String> = sqlx::query_scalar("SELECT to_regclass('waste_bins')::text")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(old_table, None);
}

#[tokio::test]
async fn attachments_and_comments_point_at_bins() {
    let app = split_app().await;

    let attachment: (String, String, Uuid) = sqlx::query_as(
        "SELECT module_key, target_kind, target_id FROM sensor_attachments WHERE sensor_id = $1",
    )
    .bind(SENSOR)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(attachment, ("bins".into(), "bin".into(), MEASURED));

    let comment: (Option<String>, Option<String>, Uuid) =
        sqlx::query_as("SELECT target_module, target_kind, subject_id FROM comments WHERE id = $1")
            .bind(COMMENT)
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(comment, (Some("bins".into()), Some("bin".into()), MEASURED));
}

#[tokio::test]
async fn plans_keep_the_waste_key_and_their_stops() {
    let app = split_app().await;

    let module: String = sqlx::query_scalar("SELECT module_key FROM operation_plans WHERE id = $1")
        .bind(PLAN)
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(module, "waste");
    let stops: Vec<Uuid> =
        sqlx::query_scalar("SELECT stop_id FROM operation_plan_stops WHERE plan_id = $1")
            .bind(PLAN)
            .fetch_all(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(stops, [MEASURED]);
}

#[tokio::test]
async fn tenants_get_bins_in_the_state_of_waste() {
    let app = split_app().await;

    let rows = |key: &'static str| {
        let pool = app.db_pool.clone();
        async move {
            sqlx::query_as::<_, (Uuid, bool, bool)>(
                "SELECT organization_id, released, enabled FROM organization_modules
                 WHERE module_key = $1 ORDER BY organization_id",
            )
            .bind(key)
            .fetch_all(&pool)
            .await
            .unwrap()
        }
    };
    let waste = rows("waste").await;
    let bins = rows("bins").await;
    assert_eq!(bins, waste);
    let tenants: Vec<_> = bins
        .into_iter()
        .filter(|(org, ..)| [ON, OFF, LOCKED, UNRELEASED].contains(org))
        .collect();
    assert_eq!(
        tenants,
        [
            (ON, true, true),
            (OFF, true, false),
            (UNRELEASED, false, false)
        ]
    );
}
