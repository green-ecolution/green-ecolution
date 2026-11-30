use serde_json::json;
use server::{configuration::AuthSettings, module::Module};
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness};
use uuid::Uuid;

/// Version of the last migration before stage 3 of the module epic.
pub const BEFORE_STAGE_3: i64 = 20261024100000;
pub const BEFORE_MODULE_RELEASE: i64 = 20261119204847;
pub const BEFORE_START_POINT_RESOURCE: i64 = 20261025100600;
pub const BEFORE_PLAN_SELECTABLE_RENAME: i64 = 20261123120000;

/// The registered modules followed by `extra`.
pub fn registered_and(extra: Vec<Box<dyn Module>>) -> Vec<Box<dyn Module>> {
    let mut modules = app::modules::registered();
    modules.extend(extra);
    modules
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(app::modules::registered())
        .spawn()
        .await
}

pub async fn spawn_app_with_auth(auth: AuthSettings) -> TestApp {
    TestAppBuilder::new(app::modules::registered())
        .auth(auth)
        .spawn()
        .await
}

pub async fn spawn_with_auth() -> (AuthHarness, TestApp) {
    testkit::auth::spawn_with_auth(app::modules::registered()).await
}

pub async fn spawn_app_with_modules(extra: Vec<Box<dyn Module>>) -> TestApp {
    TestAppBuilder::new(registered_and(extra)).spawn().await
}

pub async fn spawn_app_with_routing(streamlet_url: &str) -> TestApp {
    TestAppBuilder::new(app::modules::registered())
        .routing(streamlet_url)
        .spawn()
        .await
}

/// Irrigation fixtures on the shared test application.
pub(crate) trait IrrigationFixtures {
    async fn ecodrizzler_model_id(&self) -> Uuid;
    async fn sensor_of_tree(&self, tree_id: Uuid) -> Option<String>;
}

impl IrrigationFixtures for TestApp {
    async fn ecodrizzler_model_id(&self) -> Uuid {
        sqlx::query_scalar!(r#"SELECT id FROM sensor_models WHERE name = 'EcoDrizzler'"#)
            .fetch_one(&self.db_pool)
            .await
            .expect("EcoDrizzler model must exist after migrations")
    }

    async fn sensor_of_tree(&self, tree_id: Uuid) -> Option<String> {
        sqlx::query_scalar(
            "SELECT sensor_id FROM sensor_attachments
             WHERE module_key = 'irrigation' AND target_kind = 'tree' AND target_id = $1",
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

pub async fn create_cluster(app: &TestApp) -> Uuid {
    let resp = app
        .post_json(
            "/api/v1/clusters",
            &json!({
                "name": "Testcluster",
                "address": "Parkweg 1",
                "description": "Test",
                "soil_condition": "Su3",
                "tree_ids": []
            }),
        )
        .await;
    assert_eq!(resp.status().as_u16(), 201);
    let cluster: serde_json::Value = resp.json().await.unwrap();
    cluster["id"].as_str().unwrap().parse().unwrap()
}

pub async fn child_org(app: &TestApp, name: &str, parent: Uuid) -> Uuid {
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &json!({ "name": name, "parent_id": parent.to_string() }),
        )
        .await
        .json()
        .await
        .unwrap();
    Uuid::parse_str(created["id"].as_str().unwrap()).unwrap()
}

pub fn tree_target(tree_id: impl std::fmt::Display) -> serde_json::Value {
    json!({
        "target": { "module": "irrigation", "kind": "tree", "id": tree_id.to_string() }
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
