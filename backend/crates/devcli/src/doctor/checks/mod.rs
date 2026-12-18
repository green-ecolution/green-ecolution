pub mod db;
pub mod files;
pub mod ports;
pub mod sqlx;
pub mod tools;

use std::sync::Arc;

use super::{Check, Fix};

/// Shown with every finding whose fix is [`migrate_fix`]: once the working tree has new
/// `query!` call sites, the migrate binary cannot be rebuilt with the offline cache.
pub const MANUAL_MIGRATION: &str = "If `just migrate-up` cannot build the migrate binary because \
the sqlx offline cache lacks new queries, migrate by hand from backend/. This only works on a \
database that already has the base migrations; a database of the old history first needs \
`just migrate-up` from an up-to-date `main`:
  1. d=\"$(mktemp -d)\" && ln -s \"$(pwd)\"/migrations/*.sql \"$(pwd)\"/crates/modules/*/migrations/*.sql \"$d\"/ && \
cargo sqlx migrate run --ignore-missing --source \"$d\" --database-url \"$(just --evaluate db_url)\"; rm -rf \"$d\"
     (one directory with every file, so core and modules apply in version order)
  2. DATABASE_URL=\"$(just --evaluate db_url)\" cargo build --bin migrate
  3. refresh .sqlx/: recreate the sqlx_prepare database, run ./target/debug/migrate up against it, \
then cargo sqlx prepare --workspace -- --all-targets";

/// `just migrate-up` rebuilds the migrate binary first; the `build.rs` of every crate that
/// embeds migrations reruns on a changed migration directory, so the rebuild picks it up.
pub fn migrate_fix() -> Fix {
    Fix {
        command: "just migrate-up".to_owned(),
        cwd: String::new(),
        destructive: false,
    }
}

pub fn all() -> Vec<Arc<dyn Check>> {
    vec![
        Arc::new(db::DevDbMigrations),
        Arc::new(files::MigrateBinary),
        Arc::new(sqlx::SqlxCache),
        Arc::new(sqlx::SqlxPrepare),
        Arc::new(files::PackageDist),
        Arc::new(files::DomainWasm),
        Arc::new(db::Testcontainers),
        Arc::new(files::KeycloakTheme),
        Arc::new(files::ValhallaTiles),
        Arc::new(tools::Tools::default()),
        Arc::new(tools::DockerDaemon),
        Arc::new(ports::Ports),
    ]
}
