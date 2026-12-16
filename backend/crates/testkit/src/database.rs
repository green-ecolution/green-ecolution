use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError},
};

use module_kit::module::Module;
use sqlx::{Connection, Executor, PgConnection, PgPool, postgres::PgPoolOptions};
use testcontainers::{ContainerAsync, GenericImage, ImageExt, runners::AsyncRunner};
use tokio::sync::OnceCell;
use uuid::Uuid;

use crate::fixtures::ROOT_ORG_ID;

struct SharedContainer {
    _container: ContainerAsync<GenericImage>,
    host_port: u16,
}

static CONTAINER: OnceCell<SharedContainer> = OnceCell::const_new();
static CONTAINER_ID: OnceLock<String> = OnceLock::new();
static TEMPLATES: LazyLock<Mutex<HashMap<String, Arc<OnceCell<String>>>>> =
    LazyLock::new(Default::default);

// `static` destructors don't run on process exit, and the testcontainers
// `watchdog` feature only fires on SIGTERM/SIGINT/SIGQUIT — neither covers a
// clean test-runner exit. Register a libc `atexit` hook that force-removes the
// container via the docker CLI as a synchronous fallback.
//
// `-v` is load-bearing: the postgis image declares a VOLUME for the data
// directory, so every run creates an anonymous volume holding one database per
// spawned app. Without it the container goes but multiple GB of volume stay.
extern "C" fn cleanup_container_at_exit() {
    if let Some(id) = CONTAINER_ID.get() {
        let _ = std::process::Command::new("docker")
            .args(["rm", "-f", "-v", id])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// Set the variable to run a test on another PostgreSQL version.
fn image_tag() -> String {
    std::env::var("TESTKIT_POSTGIS_TAG").unwrap_or_else(|_| "17-3.5".to_owned())
}

async fn shared_container() -> &'static SharedContainer {
    CONTAINER
        .get_or_init(|| async {
            let image = GenericImage::new("postgis/postgis", &image_tag())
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

fn database_url(host_port: u16, db_name: &str) -> String {
    format!("postgres://postgres:postgres@127.0.0.1:{host_port}/{db_name}")
}

async fn admin_connection(host_port: u16) -> PgConnection {
    PgConnection::connect(&database_url(host_port, "postgres"))
        .await
        .expect("failed to connect to admin database")
}

/// The migrated blueprint every test database for this module set is cloned
/// from. Replaying all migrations once per test used to dominate the suite
/// runtime; copying a template is close to constant time regardless of how
/// many migrations exist.
async fn template_database(modules: &[Box<dyn Module>]) -> String {
    let cell = TEMPLATES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(template_key(modules))
        .or_default()
        .clone();
    cell.get_or_init(|| build_template(modules)).await.clone()
}

/// The release fixture bakes each module's default state into the template,
/// and two modules may share a key yet ship different migrations.
fn template_key(modules: &[Box<dyn Module>]) -> String {
    let mut keys: Vec<String> = modules
        .iter()
        .map(|m| {
            let mut versions: Vec<i64> = m.migrations().iter().map(|mig| mig.version).collect();
            versions.sort_unstable();
            format!("{}={}{versions:?}", m.key(), m.default_enabled())
        })
        .collect();
    keys.sort();
    keys.join(",")
}

async fn build_template(modules: &[Box<dyn Module>]) -> String {
    let host_port = shared_container().await.host_port;
    let db_name = format!("template_{}", Uuid::new_v4().simple());

    let mut admin = admin_connection(host_port).await;
    admin
        .execute(format!(r#"CREATE DATABASE "{db_name}""#).as_str())
        .await
        .expect("failed to create template database");

    let mut conn = PgConnection::connect(&database_url(host_port, &db_name))
        .await
        .expect("failed to connect to template database");
    server::migrations::migrator(modules)
        .await
        .expect("module migrations must merge")
        .run(&mut conn)
        .await
        .expect("failed to migrate template database");
    install_release_fixture(&mut conn, modules).await;
    conn.close()
        .await
        .expect("failed to close template connection");

    // CREATE DATABASE refuses a template that still has a session on it, and
    // the close above is not necessarily reaped by the server before the first
    // clone asks for it.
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
}

/// Test-only: a tenant created in a test starts with every module of the set
/// released and in its default state, like a tenant the release migration
/// carried over. Production releases nothing for a new tenant; a test of that
/// state drops the trigger first, see `TestApp::without_release_fixture`.
async fn install_release_fixture(conn: &mut PgConnection, modules: &[Box<dyn Module>]) {
    let release = if modules.is_empty() {
        String::new()
    } else {
        let values = modules
            .iter()
            .map(|m| format!("(NEW.id, '{}', TRUE, {})", m.key(), m.default_enabled()))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "IF NEW.parent_id = '{ROOT_ORG_ID}' THEN
               INSERT INTO organization_modules (organization_id, module_key, released, enabled)
               VALUES {values};
             END IF;"
        )
    };
    let sql = format!(
        "CREATE FUNCTION test_release_modules() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
           {release}
           RETURN NULL;
         END $$;
         CREATE TRIGGER test_release_modules AFTER INSERT ON organizations
         FOR EACH ROW EXECUTE FUNCTION test_release_modules();"
    );
    conn.execute(sql.as_str())
        .await
        .expect("failed to install the release fixture");
}

/// A fresh database carrying the migrations of exactly `modules`.
pub(crate) async fn migrated_database(modules: &[Box<dyn Module>]) -> PgPool {
    let template = template_database(modules).await;
    clone_database(Some(&template)).await
}

/// A fresh database without any migration applied.
pub async fn empty_database() -> PgPool {
    clone_database(None).await
}

async fn clone_database(template: Option<&str>) -> PgPool {
    let host_port = shared_container().await.host_port;
    let db_name = format!("test_{}", Uuid::new_v4().simple());
    let template_clause = template
        .map(|t| format!(r#" TEMPLATE "{t}""#))
        .unwrap_or_default();

    let mut admin = admin_connection(host_port).await;
    admin
        .execute(format!(r#"CREATE DATABASE "{db_name}"{template_clause}"#).as_str())
        .await
        .expect("failed to create test database");

    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url(host_port, &db_name))
        .await
        .expect("failed to connect to test database")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_module::{KEY, ParserOnlyModule, TestModule};

    async fn has_things_table(pool: &PgPool) -> bool {
        sqlx::query_scalar("SELECT to_regclass('test_module_things') IS NOT NULL")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[test]
    fn modules_sharing_a_key_get_separate_templates_by_migrations() {
        let with_migrations: Vec<Box<dyn Module>> =
            vec![Box::new(TestModule::new(Default::default()))];
        let without_migrations: Vec<Box<dyn Module>> =
            vec![Box::new(ParserOnlyModule::new(KEY, "any model"))];

        assert_ne!(
            template_key(&with_migrations),
            template_key(&without_migrations)
        );
    }

    #[tokio::test]
    async fn templates_differ_per_module_set() {
        let with_test_module: Vec<Box<dyn Module>> =
            vec![Box::new(TestModule::new(Default::default()))];

        let with = template_database(&with_test_module).await;
        let without = template_database(&[]).await;

        assert_ne!(with, without);
        assert!(has_things_table(&migrated_database(&with_test_module).await).await);
        assert!(!has_things_table(&migrated_database(&[]).await).await);
    }
}
