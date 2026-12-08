use std::sync::Arc;

use module_kit::module::Module;
use serde_json::{Value, json};
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness, disabled_auth_settings};
use trees_server::TreesModule;
use uuid::Uuid;

pub fn modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(TreesModule)]
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(modules()).spawn().await
}

pub async fn spawn_with_auth() -> (AuthHarness, TestApp) {
    testkit::auth::spawn_with_auth(modules()).await
}

pub async fn spawn_app_with_plugins() -> TestApp {
    TestAppBuilder::new(modules())
        .auth(disabled_auth_settings())
        .plugins()
        .spawn()
        .await
}

pub trait TreeFixtures {
    async fn ecodrizzler_model_id(&self) -> Uuid;
    /// Attaches the sensor to the tree directly, as rows the application
    /// would have written; no events fire.
    async fn attach_sensor_to_tree(&self, sensor_id: &str, tree_id: Uuid);
}

impl TreeFixtures for TestApp {
    async fn ecodrizzler_model_id(&self) -> Uuid {
        sqlx::query_scalar!(r#"SELECT id FROM sensor_models WHERE name = 'EcoDrizzler'"#)
            .fetch_one(&self.db_pool)
            .await
            .expect("EcoDrizzler model must exist after migrations")
    }

    async fn attach_sensor_to_tree(&self, sensor_id: &str, tree_id: Uuid) {
        sqlx::query(
            "INSERT INTO sensor_attachments (sensor_id, module_key, target_kind, target_id)
             VALUES ($1, 'trees', 'tree', $2)",
        )
        .bind(sensor_id)
        .bind(tree_id)
        .execute(&self.db_pool)
        .await
        .expect("test fixture attaches a sensor");
    }
}

pub fn tree_target(tree_id: impl std::fmt::Display) -> Value {
    json!({
        "target": { "module": "trees", "kind": "tree", "id": tree_id.to_string() }
    })
}

/// Registers a prepared EcoDrizzler sensor through the API and returns its id.
pub async fn create_prepared_sensor(app: &TestApp, id: &str) -> String {
    let model_id = app.ecodrizzler_model_id().await;
    let body = json!({
        "id": id,
        "sensor_type": "lorawan",
        "model_id": model_id,
        "lorawan": {
            "serial_number": "SN",
            "dev_eui": "a81758fffe0c3b52",
            "app_eui": "70b3d57ed00abcd1",
            "app_key": "00112233445566778899aabbccddeeff"
        }
    });
    let r = app.post_json("/api/v1/sensors", &body).await;
    assert_eq!(
        r.status().as_u16(),
        201,
        "expected sensor create to succeed"
    );
    id.to_owned()
}

pub fn trees_catalog() -> Arc<domain::authorization::ResourceCatalog> {
    Arc::new(domain::authorization::ResourceCatalog::new([trees_domain::TREE]).unwrap())
}

/// A tree written as a row, in the root organization.
pub struct NewTree<'a> {
    number: &'a str,
    latitude: f64,
    longitude: f64,
}

impl<'a> NewTree<'a> {
    pub fn numbered(number: &'a str) -> Self {
        Self {
            number,
            latitude: 54.79,
            longitude: 9.45,
        }
    }

    pub fn at(self, latitude: f64, longitude: f64) -> Self {
        Self {
            latitude,
            longitude,
            ..self
        }
    }
}

pub async fn insert_tree(app: &TestApp, tree: NewTree<'_>) -> Uuid {
    let planting_year = chrono::Datelike::year(&chrono::Utc::now());
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO trees
             (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
           VALUES ($1, $2, 'Eiche', $3, $4, $5, ST_SetSRID(ST_MakePoint($5, $4), 4326), 'Test', $6)"#,
    )
    .bind(id)
    .bind(planting_year)
    .bind(tree.number)
    .bind(tree.latitude)
    .bind(tree.longitude)
    .bind(testkit::ROOT_ORG_ID)
    .execute(&app.db_pool)
    .await
    .expect("test fixture inserts a tree");
    id
}
