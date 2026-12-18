use serde_json::{Value, json};
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness};
use uuid::Uuid;

/// Version of the last migration before stage 3 of the module epic.
pub const BEFORE_STAGE_3: i64 = 20261024100000;
/// Version of the last migration before the module settings moved into one table.
pub const BEFORE_MODULE_SETTINGS: i64 = 20261130100000;
/// Version of the last migration before template keys were backfilled.
pub const BEFORE_ROLE_TEMPLATE_KEYS: i64 = 20261204100100;
pub const BEFORE_MODULE_RELEASE: i64 = 20261119204847;
pub const BEFORE_START_POINT_RESOURCE: i64 = 20261025100600;
pub const BEFORE_WASTE_ROLE_TEMPLATES: i64 = 20261028100200;
pub const BEFORE_PLAN_SELECTABLE_RENAME: i64 = 20261123120000;
/// Version of the last migration before bins took over waste's bins.
pub const BEFORE_BINS_SPLIT: i64 = 20261205100000;
/// Version of the last migration before trees left irrigation.
pub const BEFORE_TREES_SPLIT: i64 = 20261209100100;
/// Version of the last migration before module tables carried their module key.
pub const BEFORE_MODULE_NAMESPACE: i64 = 20261210100200;

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(app::modules::registered())
        .spawn()
        .await
}

pub async fn get_json(app: &TestApp, path: &str) -> Value {
    let response = app.get(path).await;
    assert_eq!(response.status(), 200, "GET {path}");
    response.json().await.unwrap()
}

pub async fn spawn_with_auth() -> (AuthHarness, TestApp) {
    testkit::auth::spawn_with_auth(app::modules::registered()).await
}

/// Irrigation fixtures on the shared test application.
pub(crate) trait IrrigationFixtures {
    async fn sensor_of_tree(&self, tree_id: Uuid) -> Option<String>;
}

impl IrrigationFixtures for TestApp {
    async fn sensor_of_tree(&self, tree_id: Uuid) -> Option<String> {
        sqlx::query_scalar(
            "SELECT sensor_id FROM sensor_attachments
             WHERE module_key = 'trees' AND target_kind = 'tree' AND target_id = $1",
        )
        .bind(tree_id)
        .fetch_optional(&self.db_pool)
        .await
        .expect("test fixture reads an attachment")
    }
}

/// Keys the API lists for this build plus `extra`, in the order it returns them.
pub fn module_keys(extra: &[&str]) -> Vec<String> {
    let mut keys: Vec<String> = app::modules::registered()
        .iter()
        .map(|module| module.key().to_string())
        .chain(extra.iter().map(ToString::to_string))
        .collect();
    keys.sort();
    keys
}

pub fn listed_keys(summaries: &serde_json::Value) -> Vec<String> {
    summaries
        .as_array()
        .expect("module summaries are a list")
        .iter()
        .map(|m| m["key"].as_str().expect("summary has a key").to_string())
        .collect()
}

pub fn default_on_module_keys() -> Vec<String> {
    let mut keys: Vec<String> = app::modules::registered()
        .iter()
        .filter(|module| module.default_enabled())
        .map(|module| module.key().to_string())
        .collect();
    keys.sort();
    keys
}

pub fn registered_resources() -> Vec<domain::authorization::ResourceKey> {
    app::modules::registered()
        .iter()
        .flat_map(|module| module.resources().iter().copied())
        .collect()
}

pub fn tree_target(tree_id: impl std::fmt::Display) -> serde_json::Value {
    json!({
        "target": { "module": "trees", "kind": "tree", "id": tree_id.to_string() }
    })
}

pub async fn insert_tree(app: &TestApp, number: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
        VALUES ($1, 2020, 'Eiche', $2, $3, $4, ST_SetSRID(ST_MakePoint($4, $3), 4326), 'Test', '01980000-0000-7000-8000-000000000001')"#,
        id,
        number,
        54.79_f64,
        9.45_f64,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    id
}
