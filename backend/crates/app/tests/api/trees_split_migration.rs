use chrono::{NaiveDate, NaiveDateTime};
use sqlx::PgPool;
use testkit::{TestApp, spawn_on_history};
use uuid::{Uuid, uuid};

use crate::helpers::BEFORE_TREES_SPLIT;

const ROOT: Uuid = uuid!("01980000-0000-7000-8000-000000000001");
const ON: Uuid = uuid!("01980000-0000-7000-8000-0000000000f1");
const OFF: Uuid = uuid!("01980000-0000-7000-8000-0000000000f2");
const NO_ROW: Uuid = uuid!("01980000-0000-7000-8000-0000000000f3");
const UNRELEASED: Uuid = uuid!("01980000-0000-7000-8000-0000000000f4");

const CLUSTER: Uuid = uuid!("01980000-0000-7000-8000-0000000000a1");
const WATERED: Uuid = uuid!("01980000-0000-7000-8000-0000000000b1");
const RATED: Uuid = uuid!("01980000-0000-7000-8000-0000000000b2");
const BARE: Uuid = uuid!("01980000-0000-7000-8000-0000000000b3");
const ONLY_WATERED: Uuid = uuid!("01980000-0000-7000-8000-0000000000b4");
const ONLY_CLUSTERED: Uuid = uuid!("01980000-0000-7000-8000-0000000000b5");

const PLAN: Uuid = uuid!("01980000-0000-7000-8000-0000000000e1");
const COMMENT: Uuid = uuid!("01980000-0000-7000-8000-0000000000e2");
const PLUGIN: Uuid = uuid!("01980000-0000-7000-8000-0000000000e3");
const SENSOR: &str = "eui-trees-split-1";

fn watered_at() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 7, 1)
        .unwrap()
        .and_hms_opt(8, 30, 0)
        .unwrap()
}

/// Irrigation as it was before trees left it: a tree in a cluster with status
/// and last watering, one with only a status, one with only a last watering,
/// one with only a cluster and an unknown status, one with none; a sensor on
/// the first tree, a plugin's reference to it, a comment on the cluster and a
/// tour stopping there; tenants with irrigation on, off, locked and unreleased.
async fn seed(pool: &PgPool) {
    for (id, name) in [
        (ON, "Mit Bewässerung"),
        (OFF, "Bewässerung aus"),
        (NO_ROW, "Ohne Bewässerung"),
        (UNRELEASED, "Bewässerung nicht freigegeben"),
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
        .bind(vec![ON, OFF, NO_ROW, UNRELEASED])
        .execute(pool)
        .await
        .unwrap();
    for (org, released, enabled) in [
        (ROOT, true, true),
        (ON, true, true),
        (OFF, true, false),
        (UNRELEASED, false, false),
    ] {
        sqlx::query(
            "INSERT INTO organization_modules (organization_id, module_key, released, enabled)
             VALUES ($1, 'irrigation', $2, $3)
             ON CONFLICT (organization_id, module_key)
             DO UPDATE SET released = EXCLUDED.released, enabled = EXCLUDED.enabled",
        )
        .bind(org)
        .bind(released)
        .bind(enabled)
        .execute(pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO tree_clusters (id, name, address, description, moisture_level,
                                    watering_status, latitude, longitude, geometry, boundary,
                                    organization_id)
         VALUES ($1, 'Hafenspitze', 'Am Hafen', '', 0.4, 'moderate', 54.79, 9.44,
                 ST_SetSRID(ST_MakePoint(9.44, 54.79), 4326),
                 ST_GeomFromText('POLYGON((9.43 54.78, 9.45 54.78, 9.45 54.80, 9.43 54.78))', 4326),
                 $2)",
    )
    .bind(CLUSTER)
    .bind(ON)
    .execute(pool)
    .await
    .unwrap();
    for (id, number, cluster, status, last_watered) in [
        (WATERED, "T-1", Some(CLUSTER), "good", Some(watered_at())),
        (RATED, "T-2", None, "bad", None),
        (BARE, "T-3", None, "unknown", None),
        (ONLY_WATERED, "T-4", None, "unknown", Some(watered_at())),
        (ONLY_CLUSTERED, "T-5", Some(CLUSTER), "unknown", None),
    ] {
        sqlx::query(
            "INSERT INTO trees (id, tree_cluster_id, number, species, planting_year, latitude,
                                longitude, geometry, watering_status, last_watered,
                                organization_id)
             VALUES ($1, $2, $3, 'Tilia cordata', 2015, 54.79, 9.44,
                     ST_SetSRID(ST_MakePoint(9.44, 54.79), 4326), $4::watering_status, $5, $6)",
        )
        .bind(id)
        .bind(cluster)
        .bind(number)
        .bind(status)
        .bind(last_watered)
        .bind(ON)
        .execute(pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO sensors (id, model_id, type, organization_id, activated_at)
         SELECT $1, id, 'lorawan', $2, now() FROM sensor_models WHERE name = 'GES-1000'",
    )
    .bind(SENSOR)
    .bind(ON)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sensor_attachments (sensor_id, module_key, target_kind, target_id)
         VALUES ($1, 'irrigation', 'tree', $2)",
    )
    .bind(SENSOR)
    .bind(WATERED)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO plugins (id, slug, name, organization_id) VALUES ($1, 'kataster', 'Kataster', $2)",
    )
    .bind(PLUGIN)
    .bind(ON)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO plugin_tree_refs (plugin_id, external_id, tree_id) VALUES ($1, 'K-1', $2)",
    )
    .bind(PLUGIN)
    .bind(WATERED)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO comments (id, subject_type, subject_id, author_id, body, target_module, target_kind)
         VALUES ($1, 'target', $2, $3, 'Boden sehr trocken', 'irrigation', 'cluster')",
    )
    .bind(COMMENT)
    .bind(CLUSTER)
    .bind(Uuid::now_v7())
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO operation_plans (id, date, description, organization_id, module_key)
         VALUES ($1, '2026-07-02', 'Gießtour', $2, 'irrigation')",
    )
    .bind(PLAN)
    .bind(ON)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO operation_plan_stops (plan_id, stop_id) VALUES ($1, $2)")
        .bind(PLAN)
        .bind(CLUSTER)
        .execute(pool)
        .await
        .unwrap();
}

async fn split_app() -> TestApp {
    spawn_on_history(
        app::modules::registered(),
        &app::history::ARCHIVE,
        BEFORE_TREES_SPLIT,
        seed,
    )
    .await
}

type StateRow = (Uuid, Option<Uuid>, String, Option<NaiveDateTime>);

#[tokio::test]
async fn every_status_cluster_and_last_watered_survives() {
    let app = split_app().await;

    let trees: Vec<(Uuid, String, String, i32, Uuid)> = sqlx::query_as(
        "SELECT id, number, species, planting_year, organization_id FROM trees ORDER BY number",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(
        trees,
        [
            (WATERED, "T-1".into(), "Tilia cordata".into(), 2015, ON),
            (RATED, "T-2".into(), "Tilia cordata".into(), 2015, ON),
            (BARE, "T-3".into(), "Tilia cordata".into(), 2015, ON),
            (ONLY_WATERED, "T-4".into(), "Tilia cordata".into(), 2015, ON),
            (
                ONLY_CLUSTERED,
                "T-5".into(),
                "Tilia cordata".into(),
                2015,
                ON
            ),
        ]
    );

    let states: Vec<StateRow> = sqlx::query_as(
        "SELECT tree_id, cluster_id, watering_status::text, last_watered
         FROM irrigation_tree_states ORDER BY tree_id",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(
        states,
        [
            (WATERED, Some(CLUSTER), "good".into(), Some(watered_at())),
            (RATED, None, "bad".into(), None),
            (ONLY_WATERED, None, "unknown".into(), Some(watered_at())),
            (ONLY_CLUSTERED, Some(CLUSTER), "unknown".into(), None),
        ]
    );

    let cluster: (String, String, bool) = sqlx::query_as(
        "SELECT name, watering_status::text, boundary IS NOT NULL FROM irrigation_clusters WHERE id = $1",
    )
    .bind(CLUSTER)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(cluster, ("Hafenspitze".into(), "moderate".into(), true));
}

#[tokio::test]
async fn a_tree_without_state_gets_no_row() {
    let app = split_app().await;

    let rows: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM irrigation_tree_states WHERE tree_id = $1")
            .bind(BARE)
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(rows, 0);
    let state_columns: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.columns
         WHERE table_name = 'trees'
           AND column_name IN ('tree_cluster_id', 'watering_status', 'last_watered')",
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(state_columns, 0);
}

#[tokio::test]
async fn attachments_point_at_trees() {
    let app = split_app().await;

    let attachment: (String, String, Uuid) = sqlx::query_as(
        "SELECT module_key, target_kind, target_id FROM sensor_attachments WHERE sensor_id = $1",
    )
    .bind(SENSOR)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(attachment, ("trees".into(), "tree".into(), WATERED));
}

#[tokio::test]
async fn plugin_refs_and_cluster_comments_stay() {
    let app = split_app().await;

    let reference: (String, Uuid) =
        sqlx::query_as("SELECT external_id, tree_id FROM trees_plugin_refs WHERE plugin_id = $1")
            .bind(PLUGIN)
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(reference, ("K-1".into(), WATERED));

    let comment: (Option<String>, Option<String>, Uuid) =
        sqlx::query_as("SELECT target_module, target_kind, subject_id FROM comments WHERE id = $1")
            .bind(COMMENT)
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(
        comment,
        (Some("irrigation".into()), Some("cluster".into()), CLUSTER)
    );
}

#[tokio::test]
async fn plans_keep_the_irrigation_key() {
    let app = split_app().await;

    let module: String = sqlx::query_scalar("SELECT module_key FROM operation_plans WHERE id = $1")
        .bind(PLAN)
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(module, "irrigation");
    let stops: Vec<Uuid> =
        sqlx::query_scalar("SELECT stop_id FROM operation_plan_stops WHERE plan_id = $1")
            .bind(PLAN)
            .fetch_all(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(stops, [CLUSTER]);
}

#[tokio::test]
async fn tenants_get_trees_in_the_state_of_irrigation() {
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
    let irrigation = rows("irrigation").await;
    let trees = rows("trees").await;
    assert_eq!(trees, irrigation);
    assert!(
        trees.contains(&(ROOT, true, true)),
        "the root keeps trees on"
    );
    let tenants: Vec<_> = trees
        .into_iter()
        .filter(|(org, ..)| [ON, OFF, NO_ROW, UNRELEASED].contains(org))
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
