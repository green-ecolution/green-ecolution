use std::sync::Arc;

use domain::sensor::SensorId;
use irrigation_server::IrrigationModule;
use serde_json::{Value, json};
use server::{module::Module, service::ServiceError};
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness, disabled_auth_settings};
use uuid::Uuid;

pub fn modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(IrrigationModule)]
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(modules()).spawn().await
}

pub async fn spawn_app_with_routing(streamlet_url: &str) -> TestApp {
    TestAppBuilder::new(modules())
        .routing(streamlet_url)
        .station_kinds(&["water"])
        .spawn()
        .await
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

pub async fn child_org(app: &TestApp, name: &str, parent: Uuid) -> Uuid {
    let created: Value = app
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

pub async fn set_just_watered_ttl(app: &TestApp, org: Uuid, secs: i64) {
    sqlx::query!(
        r#"INSERT INTO irrigation_settings (organization_id, just_watered_ttl_secs)
           VALUES ($1, $2)
           ON CONFLICT (organization_id)
           DO UPDATE SET just_watered_ttl_secs = EXCLUDED.just_watered_ttl_secs"#,
        org,
        secs,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

pub async fn create_vehicle_with(app: &TestApp, capacities: Value) -> Uuid {
    let plate = format!("FL-{}", &Uuid::now_v7().simple().to_string()[..8]);
    let res = app
        .post_json(
            "/api/v1/vehicles",
            &json!({
                "number_plate": plate,
                "description": "",
                "capacities": capacities,
                "type": "transporter",
                "model": "X",
                "availability": "available",
                "driving_license": "B",
                "height": 2.0, "width": 2.0, "length": 5.0, "weight": 3.5
            }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

/// Irrigation fixtures on the shared test application.
pub trait IrrigationFixtures {
    async fn ecodrizzler_model_id(&self) -> Uuid;
    async fn ges_1000_model_id(&self) -> Uuid;
    /// Runs a flat EcoDrizzler payload through the irrigation module's parser:
    /// three watermarks (30/60/90 cm) plus temperature and humidity at 15 cm.
    async fn ingest_ecodrizzler(&self, sensor_id: &str, centibar: i32) -> Result<(), ServiceError>;
    async fn set_watering_status(&self, tree_id: &str, status: &str);
    /// Attaches the sensor to the tree directly, as rows the application
    /// would have written; no events fire.
    async fn attach_sensor_to_tree(&self, sensor_id: &str, tree_id: Uuid);
    async fn set_last_watered(&self, tree_id: &str, watered_at: &str);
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

    async fn set_last_watered(&self, tree_id: &str, watered_at: &str) {
        sqlx::query("UPDATE trees SET last_watered = $2::timestamptz WHERE id = $1::uuid")
            .bind(tree_id)
            .bind(watered_at)
            .execute(&self.db_pool)
            .await
            .expect("test fixture updates last_watered");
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

pub fn tree_target(tree_id: impl std::fmt::Display) -> Value {
    json!({
        "target": { "module": "irrigation", "kind": "tree", "id": tree_id.to_string() }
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

pub fn irrigation_catalog() -> Arc<domain::authorization::ResourceCatalog> {
    Arc::new(
        domain::authorization::ResourceCatalog::new(irrigation_server::resources::ALL).unwrap(),
    )
}
