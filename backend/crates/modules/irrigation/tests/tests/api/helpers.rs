use std::sync::Arc;

use domain::sensor::{PlausibilityReason, SensorId};
use irrigation_server::IrrigationModule;
use module_kit::{error::ServiceError, module::Module};
use serde_json::{Value, json};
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

pub async fn set_just_watered_ttl(app: &TestApp, org: Uuid, secs: i64) {
    sqlx::query!(
        r#"INSERT INTO module_settings (organization_id, module_key, key, value)
           VALUES ($1, 'irrigation', 'just_watered_ttl_secs', to_jsonb($2::bigint))
           ON CONFLICT (organization_id, module_key, key) DO UPDATE SET value = EXCLUDED.value"#,
        org,
        secs,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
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
        use module_kit::sensor_parsers::SensorPayloadParser;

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

pub async fn soil_moisture_ability_id(app: &TestApp, depth_cm: i32) -> Uuid {
    sqlx::query_scalar!(
        r#"SELECT sma.id
           FROM sensor_model_abilities sma
           JOIN sensor_models m ON m.id = sma.sensor_model_id AND m.name = 'GES-1000'
           JOIN sensor_abilities sa ON sa.id = sma.sensor_ability_id
           WHERE sa.ability = 'soil_moisture' AND sma.depth_cm = $1"#,
        depth_cm,
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap()
}

/// A reading the plausibility rules rejected, stamped with an explicit wall-clock time.
pub async fn insert_flagged_reading(
    app: &TestApp,
    sensor_id: &str,
    at: &str,
    depth_cm: i32,
    value: f64,
    reason: PlausibilityReason,
) {
    let data_id = Uuid::now_v7();
    let ability_id = soil_moisture_ability_id(app, depth_cm).await;
    sqlx::query!(
        r#"INSERT INTO sensor_data (id, sensor_id, data, updated_at)
           VALUES ($1, $2, '{}'::jsonb, $3::timestamp)"#,
        data_id,
        sensor_id,
        chrono::NaiveDateTime::parse_from_str(at, "%Y-%m-%d %H:%M:%S").unwrap(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO sensor_data_ability_values
             (sensor_data_id, sensor_model_ability_id, value, plausible, quality_reason)
           VALUES ($1, $2, $3::float8::numeric, false, $4)"#,
        data_id,
        ability_id,
        value,
        reason.to_string(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

pub fn cluster_repository(
    app: &TestApp,
) -> irrigation_server::infra::pg_cluster::PgTreeClusterRepository {
    let readings = Arc::new(server::infra::pg_sensor::PgSensorRepository::new(
        app.db_pool.clone(),
        chrono::Duration::days(1),
        3,
        &domain::sensor_model::AbilityCatalog::new(IrrigationModule.sensor_abilities())
            .expect("core and irrigation abilities are consistent"),
    ));
    irrigation_server::infra::pg_cluster::PgTreeClusterRepository::new(
        app.db_pool.clone(),
        readings,
    )
}

/// Built like `IrrigationModule::build` builds it, on the server's own bus,
/// so follow-up events run as they would behind the HTTP surface.
pub fn irrigation_cluster_service(
    app: &TestApp,
) -> Arc<irrigation_server::service::cluster_service::ClusterService> {
    use irrigation_server::infra::pg_tree::PgTreeRepository;

    let clusters = Arc::new(cluster_repository(app));
    let trees = Arc::new(PgTreeRepository::new(app.db_pool.clone()));
    Arc::new(
        irrigation_server::service::cluster_service::ClusterService::new(
            clusters.clone(),
            clusters,
            trees.clone(),
            trees,
            app.event_bus.clone(),
            Arc::new(
                server::service::target_lifecycle::TargetLifecycleService::new(
                    app.state.sensor_service.clone(),
                    app.state.comment_service.clone(),
                ),
            ),
            app.state.operation_plan_service.clone(),
        ),
    )
}

pub fn irrigation_catalog() -> Arc<domain::authorization::ResourceCatalog> {
    Arc::new(
        domain::authorization::ResourceCatalog::new(irrigation_server::resources::ALL).unwrap(),
    )
}

/// A tree written as a row: in the root organization, without a cluster, planted this
/// year (so the youngest watermark calibration applies and a reading yields a status).
pub struct NewTree<'a> {
    number: &'a str,
    organization: Uuid,
    cluster: Option<Uuid>,
    years_ago: i32,
    latitude: f64,
    longitude: f64,
}

impl<'a> NewTree<'a> {
    pub fn numbered(number: &'a str) -> Self {
        Self {
            number,
            organization: testkit::ROOT_ORG_ID,
            cluster: None,
            years_ago: 0,
            latitude: 54.79,
            longitude: 9.45,
        }
    }

    pub fn in_org(self, organization: Uuid) -> Self {
        Self {
            organization,
            ..self
        }
    }

    pub fn in_cluster(self, cluster: Uuid) -> Self {
        Self {
            cluster: Some(cluster),
            ..self
        }
    }

    pub fn planted_years_ago(self, years_ago: i32) -> Self {
        Self { years_ago, ..self }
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
    let planting_year = chrono::Datelike::year(&chrono::Utc::now()) - tree.years_ago;
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO trees
             (id, tree_cluster_id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
           VALUES ($1, $2, $3, 'Eiche', $4, $5, $6, ST_SetSRID(ST_MakePoint($6, $5), 4326), 'Test', $7)"#,
    )
    .bind(id)
    .bind(tree.cluster)
    .bind(planting_year)
    .bind(tree.number)
    .bind(tree.latitude)
    .bind(tree.longitude)
    .bind(tree.organization)
    .execute(&app.db_pool)
    .await
    .expect("test fixture inserts a tree");
    id
}
