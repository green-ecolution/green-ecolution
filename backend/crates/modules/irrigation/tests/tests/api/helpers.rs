use std::sync::Arc;

use domain::sensor::{PlausibilityReason, SensorId};
use irrigation_server::IrrigationModule;
use module_kit::{error::ServiceError, module::Module};
use serde_json::{Value, json};
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness, disabled_auth_settings};
use uuid::Uuid;

pub fn modules() -> Vec<Box<dyn Module>> {
    vec![
        Box::new(trees_server::TreesModule),
        Box::new(IrrigationModule),
    ]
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
        sqlx::query(
            "INSERT INTO irrigation_tree_states (tree_id, watering_status)
             VALUES ($1::uuid, $2::irrigation_watering_status)
             ON CONFLICT (tree_id) DO UPDATE SET watering_status = EXCLUDED.watering_status",
        )
        .bind(tree_id)
        .bind(status)
        .execute(&self.db_pool)
        .await
        .expect("test fixture updates watering status");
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

    async fn set_last_watered(&self, tree_id: &str, watered_at: &str) {
        sqlx::query(
            "INSERT INTO irrigation_tree_states (tree_id, last_watered)
             VALUES ($1::uuid, $2::timestamptz)
             ON CONFLICT (tree_id) DO UPDATE SET last_watered = EXCLUDED.last_watered",
        )
        .bind(tree_id)
        .bind(watered_at)
        .execute(&self.db_pool)
        .await
        .expect("test fixture updates last_watered");
    }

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

pub fn tree_target(tree_id: impl std::fmt::Display) -> Value {
    json!({
        "target": { "module": "trees", "kind": "tree", "id": tree_id.to_string() }
    })
}

/// A row of `irrigation_tree_states`; the tree routes no longer show it.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredState {
    pub cluster_id: Option<Uuid>,
    pub watering_status: String,
    pub last_watered: Option<chrono::NaiveDateTime>,
}

/// `None` when irrigation stores nothing for the tree.
pub async fn stored_state(app: &TestApp, tree_id: impl std::fmt::Display) -> Option<StoredState> {
    let row: Option<(Option<Uuid>, String, Option<chrono::NaiveDateTime>)> = sqlx::query_as(
        "SELECT cluster_id, watering_status::text, last_watered
         FROM irrigation_tree_states WHERE tree_id = $1::uuid",
    )
    .bind(tree_id.to_string())
    .fetch_optional(&app.db_pool)
    .await
    .expect("test fixture reads a tree state");
    row.map(|(cluster_id, watering_status, last_watered)| StoredState {
        cluster_id,
        watering_status,
        last_watered,
    })
}

pub async fn stored_status(app: &TestApp, tree_id: impl std::fmt::Display) -> String {
    stored_state(app, tree_id)
        .await
        .expect("irrigation stores a state for the tree")
        .watering_status
}

/// Trees carry no cluster any more; a tree joins one through the cluster update.
pub async fn join_cluster(app: &TestApp, cluster_id: &str, tree_id: &str) {
    let cluster: Value = app
        .get(&format!("/api/v1/irrigation/clusters/{cluster_id}"))
        .await
        .json()
        .await
        .unwrap();
    let mut tree_ids: Vec<Value> = cluster["trees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].clone())
        .collect();
    tree_ids.push(json!(tree_id));
    let res = app
        .put_json(
            &format!("/api/v1/irrigation/clusters/{cluster_id}"),
            &json!({
                "name": cluster["name"],
                "address": cluster["address"],
                "description": cluster["description"],
                "soil_condition": cluster["soil_condition"],
                "tree_ids": tree_ids,
            }),
        )
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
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
    use irrigation_server::{
        infra::pg_tree_state::PgTreeStateRepository, service::cluster_service::TreeAccess,
    };
    use trees_server::{infra::pg_tree::PgTreeRepository, port::TreeDirectoryAdapter};

    let clusters = Arc::new(cluster_repository(app));
    let states = Arc::new(PgTreeStateRepository::new(app.db_pool.clone()));
    Arc::new(
        irrigation_server::service::cluster_service::ClusterService::new(
            clusters.clone(),
            clusters,
            TreeAccess {
                directory: Arc::new(TreeDirectoryAdapter::new(Arc::new(PgTreeRepository::new(
                    app.db_pool.clone(),
                )))),
                commands: Arc::new(NoTreeCommands),
                states: states.clone(),
                state_writer: states.clone(),
                sensors: states,
            },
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

/// The sweeps under test never move trees.
struct NoTreeCommands;

#[async_trait::async_trait]
impl trees_domain::port::TreeCommands for NoTreeCommands {
    async fn transfer(
        &self,
        _ids: &[domain::Id<trees_domain::tree::Tree>],
        _to: domain::Id<domain::organization::Organization>,
    ) -> Result<(), trees_domain::port::TreeCommandError> {
        unreachable!("no test here transfers a cluster")
    }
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
             (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
           VALUES ($1, $2, 'Eiche', $3, $4, $5, ST_SetSRID(ST_MakePoint($5, $4), 4326), 'Test', $6)"#,
    )
    .bind(id)
    .bind(planting_year)
    .bind(tree.number)
    .bind(tree.latitude)
    .bind(tree.longitude)
    .bind(tree.organization)
    .execute(&app.db_pool)
    .await
    .expect("test fixture inserts a tree");
    if let Some(cluster) = tree.cluster {
        sqlx::query("INSERT INTO irrigation_tree_states (tree_id, cluster_id) VALUES ($1, $2)")
            .bind(id)
            .bind(cluster)
            .execute(&app.db_pool)
            .await
            .expect("test fixture puts the tree into its cluster");
    }
    id
}
