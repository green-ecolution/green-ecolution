use sqlx::PgPool;
use testkit::{TestApp, spawn_on_history};
use uuid::{Uuid, uuid};

use crate::helpers::BEFORE_MODULE_NAMESPACE;

const ROOT: Uuid = uuid!("01980000-0000-7000-8000-000000000001");
const CLUSTER: Uuid = uuid!("01980000-0000-7000-8000-0000000000a1");
const TREE: Uuid = uuid!("01980000-0000-7000-8000-0000000000b1");
const PLUGIN: Uuid = uuid!("01980000-0000-7000-8000-0000000000e3");

/// A cluster with soil and status, a tree in it with its own status, a
/// plugin's reference to the tree, and the enum labels as they were.
async fn seed(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO tree_clusters (id, name, address, description, moisture_level,
                                    soil_condition, watering_status, organization_id)
         VALUES ($1, 'Hafenspitze', 'Am Hafen', '', 0.4, 'Lu', 'moderate', $2)",
    )
    .bind(CLUSTER)
    .bind(ROOT)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO trees (id, number, species, planting_year, latitude, longitude,
                            organization_id)
         VALUES ($1, 'T-1', 'Tilia cordata', 2015, 54.79, 9.44, $2)",
    )
    .bind(TREE)
    .bind(ROOT)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO irrigation_tree_states (tree_id, cluster_id, watering_status)
         VALUES ($1, $2, 'just_watered')",
    )
    .bind(TREE)
    .bind(CLUSTER)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO plugins (id, slug, name, organization_id) VALUES ($1, 'kataster', 'Kataster', $2)",
    )
    .bind(PLUGIN)
    .bind(ROOT)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO plugin_tree_refs (plugin_id, external_id, tree_id) VALUES ($1, 'K-1', $2)",
    )
    .bind(PLUGIN)
    .bind(TREE)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TABLE labels_before AS
         SELECT 'watering' AS kind, enum_range(NULL::watering_status)::text[] AS labels
         UNION ALL
         SELECT 'soil', enum_range(NULL::tree_soil_condition)::text[]",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn renamed_app() -> TestApp {
    spawn_on_history(
        app::modules::registered(),
        &app::history::ARCHIVE,
        BEFORE_MODULE_NAMESPACE,
        seed,
    )
    .await
}

#[tokio::test]
async fn rows_survive_under_the_prefixed_names() {
    let app = renamed_app().await;

    let cluster: (String, String, String) = sqlx::query_as(
        "SELECT name, soil_condition::text, watering_status::text
         FROM irrigation_clusters WHERE id = $1",
    )
    .bind(CLUSTER)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(
        cluster,
        ("Hafenspitze".into(), "Lu".into(), "moderate".into())
    );

    let state: (String, String) = sqlx::query_as(
        "SELECT c.name, s.watering_status::text
         FROM irrigation_tree_states s JOIN irrigation_clusters c ON c.id = s.cluster_id
         WHERE s.tree_id = $1",
    )
    .bind(TREE)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(state, ("Hafenspitze".into(), "just_watered".into()));

    let reference: (String, Uuid) =
        sqlx::query_as("SELECT external_id, tree_id FROM trees_plugin_refs WHERE plugin_id = $1")
            .bind(PLUGIN)
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(reference, ("K-1".into(), TREE));
}

#[tokio::test]
async fn the_old_names_are_gone() {
    let app = renamed_app().await;

    let old: (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT to_regclass('tree_clusters')::text, to_regclass('plugin_tree_refs')::text,
                to_regtype('watering_status')::text, to_regtype('tree_soil_condition')::text",
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(old, (None, None, None, None));
}

#[tokio::test]
async fn the_renamed_types_keep_their_labels() {
    let app = renamed_app().await;

    let good: String = sqlx::query_scalar("SELECT 'good'::irrigation_watering_status::text")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(good, "good");

    let unchanged: (bool, bool) = sqlx::query_as(
        "SELECT
           (SELECT labels FROM labels_before WHERE kind = 'watering')
             = enum_range(NULL::irrigation_watering_status)::text[],
           (SELECT labels FROM labels_before WHERE kind = 'soil')
             = enum_range(NULL::irrigation_soil_condition)::text[]",
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(unchanged, (true, true));

    let mut columns: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT table_name::text, column_name::text, udt_name::text
         FROM information_schema.columns
         WHERE udt_name LIKE 'irrigation\\_%'",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    columns.sort();
    assert_eq!(
        columns,
        [
            (
                "irrigation_clusters".into(),
                "soil_condition".into(),
                "irrigation_soil_condition".into()
            ),
            (
                "irrigation_clusters".into(),
                "watering_status".into(),
                "irrigation_watering_status".into()
            ),
            (
                "irrigation_tree_states".into(),
                "watering_status".into(),
                "irrigation_watering_status".into()
            ),
        ]
    );
}
