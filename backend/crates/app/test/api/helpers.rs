use std::sync::{Arc, OnceLock};

use domain::sensor::SensorId;
use secrecy::SecretString;
use serde_json::json;
use server::startup::Application;
use server::{
    configuration::{AuthSettings, PluginProxySettings, Settings},
    http::AppState,
    service::ServiceError,
};
use sqlx::{Connection, Executor, PgConnection, PgPool, postgres::PgPoolOptions};
use testcontainers::{ContainerAsync, GenericImage, ImageExt, runners::AsyncRunner};
use tokio::sync::OnceCell;
use uuid::Uuid;

use crate::{auth_helpers::AuthHarness, organizations::ROOT_ORG_ID};

pub struct TestApp {
    pub address: String,
    pub port: u16,
    pub db_pool: PgPool,
    pub state: Arc<AppState>,
    pub event_bus: Arc<dyn server::service::event_bus::EventBus>,
}

impl TestApp {
    pub async fn without_release_fixture(&self) {
        sqlx::query("DROP TRIGGER test_release_modules ON organizations")
            .execute(&self.db_pool)
            .await
            .expect("release fixture is installed in every template clone");
    }

    /// Look up the seeded `EcoDrizzler` sensor model UUID. Migrations seed two
    /// well-known models by name — tests reference them through this helper
    /// since the integer ids no longer exist after the UUID migration.
    pub async fn ecodrizzler_model_id(&self) -> Uuid {
        sqlx::query_scalar!(r#"SELECT id FROM sensor_models WHERE name = 'EcoDrizzler'"#)
            .fetch_one(&self.db_pool)
            .await
            .expect("EcoDrizzler model must exist after migrations")
    }

    /// Look up the seeded `GES-1000` sensor model UUID.
    pub async fn ges_1000_model_id(&self) -> Uuid {
        sqlx::query_scalar!(r#"SELECT id FROM sensor_models WHERE name = 'GES-1000'"#)
            .fetch_one(&self.db_pool)
            .await
            .expect("GES-1000 model must exist after migrations")
    }

    pub async fn get(&self, path: &str) -> reqwest::Response {
        reqwest::Client::new()
            .get(format!("{}{}", self.address, path))
            .send()
            .await
            .expect("failed to execute request")
    }

    pub async fn post_json(&self, path: &str, body: &serde_json::Value) -> reqwest::Response {
        reqwest::Client::new()
            .post(format!("{}{}", self.address, path))
            .json(body)
            .send()
            .await
            .expect("failed to execute request")
    }

    pub async fn put_json(&self, path: &str, body: &serde_json::Value) -> reqwest::Response {
        reqwest::Client::new()
            .put(format!("{}{}", self.address, path))
            .json(body)
            .send()
            .await
            .expect("failed to execute request")
    }

    pub async fn patch_json(&self, path: &str, body: &serde_json::Value) -> reqwest::Response {
        reqwest::Client::new()
            .patch(format!("{}{}", self.address, path))
            .json(body)
            .send()
            .await
            .expect("failed to execute request")
    }

    pub async fn delete(&self, path: &str) -> reqwest::Response {
        reqwest::Client::new()
            .delete(format!("{}{}", self.address, path))
            .send()
            .await
            .expect("failed to execute request")
    }

    pub async fn post_json_with_bearer(
        &self,
        path: &str,
        body: &serde_json::Value,
        token: &str,
    ) -> reqwest::Response {
        reqwest::Client::new()
            .post(format!("{}{}", self.address, path))
            .bearer_auth(token)
            .json(body)
            .send()
            .await
            .expect("failed to execute request")
    }

    pub async fn put_json_with_bearer(
        &self,
        path: &str,
        body: &serde_json::Value,
        token: &str,
    ) -> reqwest::Response {
        reqwest::Client::new()
            .put(format!("{}{}", self.address, path))
            .bearer_auth(token)
            .json(body)
            .send()
            .await
            .expect("failed to execute request")
    }

    pub async fn get_with_bearer(&self, path: &str, token: &str) -> reqwest::Response {
        reqwest::Client::new()
            .get(format!("{}{}", self.address, path))
            .bearer_auth(token)
            .send()
            .await
            .expect("failed to execute request")
    }

    pub async fn delete_with_bearer(&self, path: &str, token: &str) -> reqwest::Response {
        reqwest::Client::new()
            .delete(format!("{}{}", self.address, path))
            .bearer_auth(token)
            .send()
            .await
            .expect("failed to execute request")
    }

    /// Runs a flat EcoDrizzler payload through the irrigation module's parser:
    /// three watermarks (30/60/90 cm) plus temperature and humidity at 15 cm.
    pub async fn ingest_ecodrizzler(
        &self,
        sensor_id: &str,
        centibar: i32,
    ) -> Result<(), ServiceError> {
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
    pub async fn set_watering_status(&self, tree_id: &str, status: &str) {
        sqlx::query("UPDATE trees SET watering_status = $2::watering_status WHERE id = $1::uuid")
            .bind(tree_id)
            .bind(status)
            .execute(&self.db_pool)
            .await
            .expect("test fixture updates watering status");
    }

    /// Attaches the sensor to the tree directly, as rows the application
    /// would have written; no events fire.
    pub async fn attach_sensor_to_tree(&self, sensor_id: &str, tree_id: Uuid) {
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

    /// The sensor attached to the tree, read straight from the table.
    pub async fn sensor_of_tree(&self, tree_id: Uuid) -> Option<String> {
        sqlx::query_scalar(
            "SELECT sensor_id FROM sensor_attachments
             WHERE module_key = 'irrigation' AND target_kind = 'tree' AND target_id = $1",
        )
        .bind(tree_id)
        .fetch_optional(&self.db_pool)
        .await
        .expect("test fixture reads an attachment")
    }

    pub async fn set_last_watered(&self, tree_id: &str, watered_at: &str) {
        sqlx::query("UPDATE trees SET last_watered = $2::timestamptz WHERE id = $1::uuid")
            .bind(tree_id)
            .bind(watered_at)
            .execute(&self.db_pool)
            .await
            .expect("test fixture updates last_watered");
    }
}

struct SharedContainer {
    _container: ContainerAsync<GenericImage>,
    host_port: u16,
}

static CONTAINER: OnceCell<SharedContainer> = OnceCell::const_new();
static CONTAINER_ID: OnceLock<String> = OnceLock::new();
static TEMPLATE_DB: OnceCell<String> = OnceCell::const_new();

// `static` destructors don't run on process exit, and the testcontainers
// `watchdog` feature only fires on SIGTERM/SIGINT/SIGQUIT — neither covers a
// clean test-runner exit. Register a libc `atexit` hook that force-removes the
// container via the docker CLI as a synchronous fallback.
//
// `-v` is load-bearing: the postgis image declares a VOLUME for the data
// directory, so every run creates an anonymous volume holding one database per
// `spawn_app`. Without it the container goes but multiple GB of volume stay.
extern "C" fn cleanup_container_at_exit() {
    if let Some(id) = CONTAINER_ID.get() {
        let _ = std::process::Command::new("docker")
            .args(["rm", "-f", "-v", id])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

async fn shared_container() -> &'static SharedContainer {
    CONTAINER
        .get_or_init(|| async {
            let image = GenericImage::new("postgis/postgis", "17-3.5")
                .with_exposed_port(5432.into())
                .with_wait_for(testcontainers::core::WaitFor::message_on_stderr(
                    "database system is ready to accept connections",
                ))
                .with_env_var("POSTGRES_USER", "postgres")
                .with_env_var("POSTGRES_PASSWORD", "postgres")
                .with_env_var("POSTGRES_DB", "postgres");

            let container = image
                .start()
                .await
                .expect("failed to start postgis container");

            let host_port = container
                .get_host_port_ipv4(5432)
                .await
                .expect("failed to get postgres port");

            CONTAINER_ID
                .set(container.id().to_string())
                .expect("container id already set");
            unsafe { libc::atexit(cleanup_container_at_exit) };

            SharedContainer {
                _container: container,
                host_port,
            }
        })
        .await
}

async fn admin_connection(host_port: u16) -> PgConnection {
    PgConnection::connect(&format!(
        "postgres://postgres:postgres@127.0.0.1:{host_port}/postgres"
    ))
    .await
    .expect("failed to connect to admin database")
}

/// The migrated blueprint every test database is cloned from. Replaying all
/// migrations once per test used to dominate the suite runtime; copying a
/// template is close to constant time regardless of how many migrations exist.
async fn template_database() -> &'static str {
    TEMPLATE_DB
        .get_or_init(|| async {
            let host_port = shared_container().await.host_port;
            let db_name = format!("template_{}", Uuid::new_v4().simple());

            let mut admin = admin_connection(host_port).await;
            admin
                .execute(format!(r#"CREATE DATABASE "{db_name}""#).as_str())
                .await
                .expect("failed to create template database");

            let mut conn = PgConnection::connect(&format!(
                "postgres://postgres:postgres@127.0.0.1:{host_port}/{db_name}"
            ))
            .await
            .expect("failed to connect to template database");
            server::migrations::migrator(&template_modules())
                .await
                .expect("module migrations must merge")
                .run(&mut conn)
                .await
                .expect("failed to migrate template database");
            install_release_fixture(&mut conn).await;
            conn.close()
                .await
                .expect("failed to close template connection");

            // CREATE DATABASE refuses a template that still has a session on
            // it, and the close above is not necessarily reaped by the server
            // before the first clone asks for it.
            admin
                .execute(
                    format!(
                        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
                         WHERE datname = '{db_name}' AND pid <> pg_backend_pid()"
                    )
                    .as_str(),
                )
                .await
                .expect("failed to drain template connections");

            db_name
        })
        .await
}

/// Test-only: a tenant created in a test starts with every module released
/// and in its default state, like a tenant the release migration carried
/// over. Production releases nothing for a new tenant; a test of that state
/// drops the trigger first, see `TestApp::without_release_fixture`.
async fn install_release_fixture(conn: &mut PgConnection) {
    let values = template_modules()
        .iter()
        .map(|m| format!("(NEW.id, '{}', TRUE, {})", m.key(), m.default_enabled()))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "CREATE FUNCTION test_release_modules() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
           IF NEW.parent_id = '{ROOT_ORG_ID}' THEN
             INSERT INTO organization_modules (organization_id, module_key, released, enabled)
             VALUES {values};
           END IF;
           RETURN NULL;
         END $$;
         CREATE TRIGGER test_release_modules AFTER INSERT ON organizations
         FOR EACH ROW EXECUTE FUNCTION test_release_modules();"
    );
    conn.execute(sql.as_str())
        .await
        .expect("failed to install the release fixture");
}

pub async fn set_module(app: &TestApp, holder: Uuid, key: &str, released: bool, enabled: bool) {
    sqlx::query(
        "INSERT INTO organization_modules (organization_id, module_key, released, enabled)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (organization_id, module_key)
         DO UPDATE SET released = EXCLUDED.released, enabled = EXCLUDED.enabled",
    )
    .bind(holder)
    .bind(key)
    .bind(released)
    .bind(enabled)
    .execute(&app.db_pool)
    .await
    .unwrap();
}

/// Modules whose migrations every test database carries. The test module is
/// included so any test can mount it without migrating a database of its own.
pub fn irrigation_catalog() -> std::sync::Arc<domain::authorization::ResourceCatalog> {
    std::sync::Arc::new(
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

pub async fn template_count(app: &TestApp) -> usize {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM roles WHERE organization_id IS NULL")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    usize::try_from(count).unwrap()
}

pub fn template_modules() -> Vec<Box<dyn server::module::Module>> {
    let mut modules = app::modules::registered();
    modules.push(Box::new(crate::test_module::TestModule::new(
        Default::default(),
    )));
    modules
}

pub async fn spawn_app_with_modules(modules: Vec<Box<dyn server::module::Module>>) -> TestApp {
    try_spawn_app_with_modules(modules)
        .await
        .expect("failed to build application")
}

pub async fn try_spawn_app_with_modules(
    modules: Vec<Box<dyn server::module::Module>>,
) -> Result<TestApp, std::io::Error> {
    try_spawn_app_with_modules_and_auth(modules, disabled_auth_settings()).await
}

pub async fn spawn_app_with_modules_and_auth(
    modules: Vec<Box<dyn server::module::Module>>,
    auth: AuthSettings,
) -> TestApp {
    try_spawn_app_with_modules_and_auth(modules, auth)
        .await
        .expect("failed to build application")
}

pub async fn try_spawn_app_with_modules_and_auth(
    modules: Vec<Box<dyn server::module::Module>>,
    auth: AuthSettings,
) -> Result<TestApp, std::io::Error> {
    // Core features (plans, sensor targets) hang off irrigation, so every test
    // application runs it.
    let mut all_modules = app::modules::registered();
    all_modules.extend(modules);
    try_spawn_app_with_exact_modules(all_modules, auth).await
}

pub async fn spawn_app_with_exact_modules(
    modules: Vec<Box<dyn server::module::Module>>,
) -> TestApp {
    try_spawn_app_with_exact_modules(modules, disabled_auth_settings())
        .await
        .expect("failed to build application")
}

async fn try_spawn_app_with_exact_modules(
    all_modules: Vec<Box<dyn server::module::Module>>,
    auth: AuthSettings,
) -> Result<TestApp, std::io::Error> {
    let mut settings = Settings::for_test(auth);
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    spawn_modules_with_settings(all_modules, settings).await
}

async fn spawn_modules_with_settings(
    all_modules: Vec<Box<dyn server::module::Module>>,
    settings: Settings,
) -> Result<TestApp, std::io::Error> {
    let container = shared_container().await;
    let (_db_name, db_pool) = create_test_database(container.host_port).await;
    let app = Application::build(db_pool.clone(), "127.0.0.1:0", settings, all_modules).await?;
    let port = app.port();
    let state = app.state();
    let event_bus = app.event_bus();
    tokio::spawn(app.run_until_stopped());
    Ok(TestApp {
        address: format!("http://127.0.0.1:{port}"),
        port,
        db_pool,
        state,
        event_bus,
    })
}

async fn create_test_database(host_port: u16) -> (String, PgPool) {
    let template = template_database().await;
    clone_database(host_port, Some(template)).await
}

async fn clone_database(host_port: u16, template: Option<&str>) -> (String, PgPool) {
    let db_name = format!("test_{}", Uuid::new_v4().simple());
    let template_clause = template
        .map(|t| format!(r#" TEMPLATE "{t}""#))
        .unwrap_or_default();

    let mut admin = admin_connection(host_port).await;
    admin
        .execute(format!(r#"CREATE DATABASE "{db_name}"{template_clause}"#).as_str())
        .await
        .expect("failed to create test database");

    let connection_string = format!("postgres://postgres:postgres@127.0.0.1:{host_port}/{db_name}");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&connection_string)
        .await
        .expect("failed to connect to test database");

    (db_name, pool)
}

/// Version of the last migration before stage 3 of the module epic.
pub const BEFORE_STAGE_3: i64 = 20261024100000;
pub const BEFORE_MODULE_RELEASE: i64 = 20261119204847;
pub const BEFORE_START_POINT_RESOURCE: i64 = 20261025100600;
pub const BEFORE_PLAN_SELECTABLE_RENAME: i64 = 20261123120000;

/// Builds a database that stops at `cutoff`, lets the test seed data in the
/// old schema, then applies everything after it and starts the app.
pub async fn spawn_app_on_migrated_until<F>(cutoff: i64, seed: F) -> TestApp
where
    F: AsyncFnOnce(&PgPool),
{
    let container = shared_container().await;
    let (_db_name, pool) = clone_database(container.host_port, None).await;

    let modules = template_modules();
    server::migrations::migrator_until(&modules, cutoff)
        .await
        .expect("early migrator")
        .run(&pool)
        .await
        .expect("early migrations");
    seed(&pool).await;
    server::migrations::migrator(&modules)
        .await
        .expect("migrator")
        .run(&pool)
        .await
        .expect("remaining migrations");

    let mut settings = Settings::for_test(disabled_auth_settings());
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    // The start point list answers 503 while routing is off; listing never calls the optimizer.
    settings.routing.enabled = true;
    settings.routing.streamlet_url = "http://127.0.0.1:1".to_string();
    start_app_on_pool(pool, settings).await
}

// `issuer_url` must still match `/realms/<name>` even when `enabled = false`
// — `KeycloakClient::new` parses it at boot regardless.
pub fn disabled_auth_settings() -> AuthSettings {
    AuthSettings {
        enabled: false,
        issuer_url: "http://127.0.0.1:1/realms/test".to_string(),
        frontend_client_id: "frontend".to_string(),
        backend_client_id: "backend".to_string(),
        backend_client_secret: SecretString::from("test".to_string()),
        jwks_refresh_interval_secs: 60,
        jwks_refresh_timeout_secs: 5,
        default_redirect_url: "http://127.0.0.1/cb".to_string(),
        expected_audience: None,
    }
}

pub async fn spawn_app() -> TestApp {
    spawn_app_with_auth(disabled_auth_settings()).await
}

pub async fn spawn_app_with_auth(auth: AuthSettings) -> TestApp {
    let mut settings = Settings::for_test(auth);
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    spawn_with_settings(settings).await
}

pub async fn spawn_app_with_routing(streamlet_url: &str) -> TestApp {
    spawn_app_with_routing_and_auth(streamlet_url, disabled_auth_settings()).await
}

pub async fn spawn_app_with_routing_and_auth(streamlet_url: &str, auth: AuthSettings) -> TestApp {
    let mut settings = Settings::for_test(auth);
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    settings.routing.enabled = true;
    settings.routing.streamlet_url = streamlet_url.to_string();
    let app = spawn_with_settings(settings).await;
    seed_routing_depots(&app.db_pool).await;
    app
}

pub async fn spawn_app_with_valhalla_and_auth(
    streamlet_url: &str,
    valhalla_url: &str,
    auth: AuthSettings,
) -> TestApp {
    let mut settings = Settings::for_test(auth);
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    settings.routing.enabled = true;
    settings.routing.streamlet_url = streamlet_url.to_string();
    settings.routing.valhalla_url = valhalla_url.to_string();
    let app = spawn_with_settings(settings).await;
    seed_routing_depots(&app.db_pool).await;
    app
}

pub async fn spawn_app_with_modules_and_routing(
    modules: Vec<Box<dyn server::module::Module>>,
    streamlet_url: &str,
) -> TestApp {
    let mut settings = Settings::for_test(disabled_auth_settings());
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    settings.routing.enabled = true;
    settings.routing.streamlet_url = streamlet_url.to_string();
    let mut all_modules = app::modules::registered();
    all_modules.extend(modules);
    let app = spawn_modules_with_settings(all_modules, settings)
        .await
        .expect("failed to build application");
    seed_routing_depots(&app.db_pool).await;
    app
}

pub async fn spawn_app_with_plugins() -> TestApp {
    spawn_app_with_plugins_and_auth(disabled_auth_settings()).await
}

/// Same as [`spawn_app_with_plugins`], but with a chosen `application.base_url`
/// so a test can submit a plugin `frontend_target` matching the app's own
/// origin and assert it is rejected.
pub async fn spawn_app_with_plugins_and_base_url(base_url: &str) -> TestApp {
    let mut settings = Settings::for_test(disabled_auth_settings());
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    settings.plugins.enabled = true;
    settings.application.base_url = url::Url::parse(base_url).expect("test base_url");
    spawn_with_settings(settings).await
}

pub async fn spawn_app_with_plugins_and_auth(auth: AuthSettings) -> TestApp {
    let mut settings = Settings::for_test(auth);
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    settings.plugins.enabled = true;
    spawn_with_settings(settings).await
}

pub async fn spawn_app_with_plugin_proxy(proxy: PluginProxySettings) -> TestApp {
    spawn_app_with_plugin_proxy_and_auth(proxy, disabled_auth_settings()).await
}

pub async fn spawn_app_with_plugin_proxy_and_auth(
    proxy: PluginProxySettings,
    auth: AuthSettings,
) -> TestApp {
    let mut settings = Settings::for_test(auth);
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    settings.plugins.enabled = true;
    settings.plugins.proxy = Some(proxy);
    spawn_with_settings(settings).await
}

/// Installs an enabled plugin in the root org and returns its plaintext key.
pub async fn install_plugin(app: &TestApp, slug: &str, permissions: &[&str]) -> String {
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/plugins",
            &json!({
                "slug": slug,
                "name": slug,
                "organization_id": ROOT_ORG_ID,
                "permissions": permissions,
                "required_permissions": [],
                "frontend": { "mode": "none" }
            }),
        )
        .await
        .json()
        .await
        .expect("install failed");

    app.patch_json(
        &format!("/api/v1/plugins/{slug}"),
        &json!({ "enabled": true }),
    )
    .await;

    created["key"]
        .as_str()
        .expect("no key returned")
        .to_string()
}

/// Seeds the same start points the production seed file provides, plus a
/// "Depot Nord" the routing tests select by name (lat≈54.81).
async fn seed_routing_depots(pool: &sqlx::PgPool) {
    sqlx::query(
        r#"INSERT INTO depots (id, name, latitude, longitude, geometry, replenishes, is_default, organization_id) VALUES
           (gen_random_uuid(), 'Betriebshof Schleswiger Straße', 54.76879146396569, 9.434803531218018, ST_SetSRID(ST_MakePoint(9.434803531218018, 54.76879146396569), 4326), '{water}', TRUE, '01980000-0000-7000-8000-000000000001'),
           (gen_random_uuid(), 'Klärwerk Kielseng', 54.80518123149477, 9.447145106541388, ST_SetSRID(ST_MakePoint(9.447145106541388, 54.80518123149477), 4326), '{water}', FALSE, '01980000-0000-7000-8000-000000000001'),
           (gen_random_uuid(), 'Depot Nord', 54.81, 9.45, ST_SetSRID(ST_MakePoint(9.45, 54.81), 4326), '{}', FALSE, '01980000-0000-7000-8000-000000000001')"#,
    )
    .execute(pool)
    .await
    .expect("failed to seed depots");
}

/// Seeds an org below ROOT, a role with exactly `permissions`, and a user
/// holding it. Generalizes `authorization.rs::seed_admin_in_new_org` (which
/// always copies the full admin template) with an explicit permission set.
/// Returns (org_id, bearer token).
pub async fn seed_user_with_permissions(
    harness: &AuthHarness,
    app: &TestApp,
    org_name: &str,
    permissions: &[&str],
) -> (Uuid, String) {
    let (org_id, token, _user_id) =
        seed_user_with_permissions_and_id(harness, app, org_name, permissions).await;
    (org_id, token)
}

/// Same as [`seed_user_with_permissions`], but also hands back the seeded
/// user's id so a caller can mock its Keycloak identity via
/// `AuthHarness::mock_identity_lookups`.
pub async fn seed_user_with_permissions_and_id(
    harness: &AuthHarness,
    app: &TestApp,
    org_name: &str,
    permissions: &[&str],
) -> (Uuid, String, Uuid) {
    let org_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO organizations (id, parent_id, name) VALUES (gen_random_uuid(), $1::uuid, $2) RETURNING id"#,
        Uuid::parse_str(ROOT_ORG_ID).unwrap(),
        org_name
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    let permissions: Vec<String> = permissions.iter().map(|p| p.to_string()).collect();
    let role_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO roles (id, organization_id, name, permissions)
           VALUES (gen_random_uuid(), $1, 'Test-Rolle', $2)
           RETURNING id"#,
        org_id,
        &permissions,
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    let user_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)"#,
        user_id,
        org_id
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO role_assignments (user_id, role_id) VALUES ($1, $2)"#,
        user_id,
        role_id
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    let token = harness.sign_token(json!({ "sub": user_id.to_string() }));
    (org_id, token, user_id)
}

async fn spawn_with_settings(settings: Settings) -> TestApp {
    let container = shared_container().await;
    let (_db_name, db_pool) = create_test_database(container.host_port).await;
    start_app_on_pool(db_pool, settings).await
}

async fn start_app_on_pool(db_pool: PgPool, settings: Settings) -> TestApp {
    let app = Application::build(
        db_pool.clone(),
        "127.0.0.1:0",
        settings,
        app::modules::registered(),
    )
    .await
    .expect("failed to build application");
    let port = app.port();
    let state = app.state();
    let event_bus = app.event_bus();
    tokio::spawn(app.run_until_stopped());

    TestApp {
        address: format!("http://127.0.0.1:{port}"),
        port,
        db_pool,
        state,
        event_bus,
    }
}
