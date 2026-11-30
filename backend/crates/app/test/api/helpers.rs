use std::sync::Arc;

use domain::sensor::SensorId;
use serde_json::json;
use server::{
    configuration::{AuthSettings, PluginProxySettings},
    module::Module,
    service::ServiceError,
};
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness, disabled_auth_settings};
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
    spawn_app_with_routing_and_auth(streamlet_url, disabled_auth_settings()).await
}

pub async fn spawn_app_with_routing_and_auth(streamlet_url: &str, auth: AuthSettings) -> TestApp {
    TestAppBuilder::new(app::modules::registered())
        .auth(auth)
        .routing(streamlet_url)
        .spawn()
        .await
}

pub async fn spawn_app_with_plugins() -> TestApp {
    spawn_app_with_plugins_and_auth(disabled_auth_settings()).await
}

pub async fn spawn_app_with_plugins_and_auth(auth: AuthSettings) -> TestApp {
    TestAppBuilder::new(app::modules::registered())
        .auth(auth)
        .plugins()
        .spawn()
        .await
}

pub async fn spawn_app_with_plugin_proxy(proxy: PluginProxySettings) -> TestApp {
    TestAppBuilder::new(app::modules::registered())
        .plugin_proxy(proxy)
        .spawn()
        .await
}

/// Irrigation fixtures on the shared test application.
pub(crate) trait IrrigationFixtures {
    async fn ecodrizzler_model_id(&self) -> Uuid;
    async fn ges_1000_model_id(&self) -> Uuid;
    /// Runs a flat EcoDrizzler payload through the irrigation module's parser:
    /// three watermarks (30/60/90 cm) plus temperature and humidity at 15 cm.
    async fn ingest_ecodrizzler(&self, sensor_id: &str, centibar: i32) -> Result<(), ServiceError>;
    async fn set_watering_status(&self, tree_id: &str, status: &str);
    /// Attaches the sensor to the tree directly, as rows the application
    /// would have written; no events fire.
    async fn attach_sensor_to_tree(&self, sensor_id: &str, tree_id: Uuid);
    async fn sensor_of_tree(&self, tree_id: Uuid) -> Option<String>;
}

impl IrrigationFixtures for TestApp {
    async fn ecodrizzler_model_id(&self) -> Uuid {
        sqlx::query_scalar!(r#"SELECT id FROM sensor_models WHERE name = 'EcoDrizzler'"#)
            .fetch_one(&self.db_pool)
            .await
            .expect("EcoDrizzler model must exist after migrations")
    }

    async fn ges_1000_model_id(&self) -> Uuid {
        sqlx::query_scalar!(r#"SELECT id FROM sensor_models WHERE name = 'GES-1000'"#)
            .fetch_one(&self.db_pool)
            .await
            .expect("GES-1000 model must exist after migrations")
    }

    async fn ingest_ecodrizzler(&self, sensor_id: &str, centibar: i32) -> Result<(), ServiceError> {
        use server::service::sensor_parsers::SensorPayloadParser;

        let model_id = self.ecodrizzler_model_id().await;
        let model = self
            .state
            .sensor_service
            .model_by_id(domain::Id::new(model_id))
            .await
            .expect("ecodrizzler model exists");
        let watermarks: Vec<_> = [30, 60, 90]
            .iter()
            .map(|depth| json!({ "depth": depth, "resistance": 0, "centibar": centibar }))
            .collect();
        let body = json!({
            "device": sensor_id,
            "battery": 3.6,
            "humidity": 0.4,
            "temperature": 18.0,
            "latitude": 54.79,
            "longitude": 9.45,
            "watermarks": watermarks,
        });
        let ingest = irrigation_server::sensor_parsers::EcoDrizzlerParser
            .parse(
                &model,
                &body,
                SensorId::new(sensor_id).expect("valid sensor id"),
            )
            .expect("the payload is a valid EcoDrizzler shape");
        self.state.sensor_service.ingest_reading(ingest).await
    }

    // Raw sqlx::query so this fixture doesn't need an offline-cache entry.
    async fn set_watering_status(&self, tree_id: &str, status: &str) {
        sqlx::query("UPDATE trees SET watering_status = $2::watering_status WHERE id = $1::uuid")
            .bind(tree_id)
            .bind(status)
            .execute(&self.db_pool)
            .await
            .expect("test fixture updates watering status");
    }

    async fn attach_sensor_to_tree(&self, sensor_id: &str, tree_id: Uuid) {
        sqlx::query(
            "INSERT INTO sensor_attachments (sensor_id, module_key, target_kind, target_id)
             VALUES ($1, 'irrigation', 'tree', $2)",
        )
        .bind(sensor_id)
        .bind(tree_id)
        .execute(&self.db_pool)
        .await
        .expect("test fixture attaches a sensor");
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

pub fn irrigation_catalog() -> Arc<domain::authorization::ResourceCatalog> {
    Arc::new(
        domain::authorization::ResourceCatalog::new(irrigation_server::resources::ALL).unwrap(),
    )
}

/// Built like `IrrigationModule::build` builds it, on the server's own bus,
/// so follow-up events run as they would behind the HTTP surface.
pub fn irrigation_cluster_service(
    app: &TestApp,
) -> Arc<irrigation_server::service::cluster_service::ClusterService> {
    use irrigation_server::infra::{
        pg_cluster::PgTreeClusterRepository, pg_tree::PgTreeRepository,
    };

    let clusters = Arc::new(PgTreeClusterRepository::new(app.db_pool.clone()));
    let trees = Arc::new(PgTreeRepository::new(app.db_pool.clone()));
    Arc::new(
        irrigation_server::service::cluster_service::ClusterService::new(
            clusters.clone(),
            clusters,
            trees.clone(),
            trees,
            app.state.sensor_service.clone(),
            app.event_bus.clone(),
            app.state.comment_service.clone(),
            app.state.operation_plan_service.clone(),
        ),
    )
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

pub async fn create_tree_with_sensor(app: &TestApp, sensor_id: &str) -> reqwest::Response {
    let body = json!({
        "species": "Eiche",
        "number": format!("T-{sensor_id}"),
        "planting_year": 2020,
        "latitude": 53.56,
        "longitude": 9.98,
        "description": "Testbaum",
        "sensor_id": sensor_id
    });
    app.post_json("/api/v1/trees", &body).await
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
