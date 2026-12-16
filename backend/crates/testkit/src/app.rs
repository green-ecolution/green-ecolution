use std::sync::Arc;

use module_kit::module::Module;
use server::{
    configuration::{AuthSettings, PluginProxySettings, Settings},
    http::AppState,
    service::event_bus::EventBus,
    startup::Application,
};
use sqlx::{PgPool, migrate::Migrator};

use crate::{
    database::{empty_database, migrated_database},
    fixtures::{disabled_auth_settings, seed_routing_depots},
};

pub struct TestApp {
    pub address: String,
    pub port: u16,
    pub db_pool: PgPool,
    pub state: Arc<AppState>,
    pub event_bus: Arc<dyn EventBus>,
}

impl TestApp {
    pub async fn without_release_fixture(&self) {
        sqlx::query("DROP TRIGGER test_release_modules ON organizations")
            .execute(&self.db_pool)
            .await
            .expect("release fixture is installed in every template clone");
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
}

/// Starts the application with exactly the given modules, on a database that
/// carries exactly their migrations.
pub struct TestAppBuilder {
    modules: Vec<Box<dyn Module>>,
    settings: Settings,
    seed_depots: bool,
    station_kinds: Vec<String>,
}

impl TestAppBuilder {
    pub fn new(modules: Vec<Box<dyn Module>>) -> Self {
        Self {
            modules,
            settings: test_settings(),
            seed_depots: false,
            station_kinds: Vec::new(),
        }
    }

    pub fn auth(mut self, auth: AuthSettings) -> Self {
        self.settings.auth = auth;
        self
    }

    /// Turns routing on against `streamlet_url` and seeds two stations named
    /// like the production seed (default first) that replenish `station_kinds`,
    /// plus a "Depot Nord" without capacities.
    pub fn routing(mut self, streamlet_url: &str) -> Self {
        self.settings.routing.enabled = true;
        self.settings.routing.streamlet_url = streamlet_url.to_string();
        self.seed_depots = true;
        self
    }

    /// The capacity kinds the two seeded stations replenish; none unless set.
    pub fn station_kinds(mut self, kinds: &[&str]) -> Self {
        self.station_kinds = kinds.iter().map(ToString::to_string).collect();
        self
    }

    pub fn valhalla(mut self, url: &str) -> Self {
        self.settings.routing.valhalla_url = url.to_string();
        self
    }

    pub fn plugins(mut self) -> Self {
        self.settings.plugins.enabled = true;
        self
    }

    pub fn plugin_proxy(mut self, proxy: PluginProxySettings) -> Self {
        self.settings.plugins.enabled = true;
        self.settings.plugins.proxy = Some(proxy);
        self
    }

    pub fn base_url(mut self, base_url: &str) -> Self {
        self.settings.application.base_url = url::Url::parse(base_url).expect("test base_url");
        self
    }

    pub fn configure(mut self, configure: impl FnOnce(&mut Settings)) -> Self {
        configure(&mut self.settings);
        self
    }

    pub async fn spawn(self) -> TestApp {
        self.try_spawn().await.expect("failed to build application")
    }

    pub async fn try_spawn(self) -> Result<TestApp, std::io::Error> {
        let pool = migrated_database(&self.modules).await;
        let app = start(pool, self.settings, self.modules).await?;
        if self.seed_depots {
            seed_routing_depots(&app.db_pool, &self.station_kinds).await;
        }
        Ok(app)
    }
}

/// `history` up to and including version `cutoff`.
pub fn history_until(history: &Migrator, cutoff: i64) -> Migrator {
    Migrator {
        migrations: history
            .iter()
            .filter(|migration| migration.version <= cutoff)
            .cloned()
            .collect(),
        ..Migrator::DEFAULT
    }
}

/// Builds a database that stops at version `cutoff` of `history`, lets the
/// test seed data in the old schema, then applies the rest of `history` and
/// starts the app. Routing is on, so the start point list answers; listing
/// never calls the optimizer.
pub async fn spawn_on_history<F>(
    modules: Vec<Box<dyn Module>>,
    history: &'static Migrator,
    cutoff: i64,
    seed: F,
) -> TestApp
where
    F: AsyncFnOnce(&PgPool),
{
    let pool = empty_database().await;
    history_until(history, cutoff)
        .run(&pool)
        .await
        .expect("early migrations");
    seed(&pool).await;
    history.run(&pool).await.expect("remaining migrations");

    let mut settings = test_settings();
    settings.routing.enabled = true;
    settings.routing.streamlet_url = "http://127.0.0.1:1".to_string();
    start(pool, settings, modules)
        .await
        .expect("failed to build application")
}

fn test_settings() -> Settings {
    let mut settings = Settings::for_test(disabled_auth_settings());
    settings.info.health_check_interval_secs = 1;
    settings.info.update_check_repo = None;
    settings
}

async fn start(
    db_pool: PgPool,
    settings: Settings,
    modules: Vec<Box<dyn Module>>,
) -> Result<TestApp, std::io::Error> {
    let app = Application::build(db_pool.clone(), "127.0.0.1:0", settings, modules).await?;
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
