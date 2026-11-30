//! Integration-test harness: starts the application with a given module list
//! against a fresh Postgres database that carries exactly those modules'
//! migrations.

mod app;
pub mod auth;
mod database;
mod fixtures;
pub mod test_module;

pub use app::{TestApp, TestAppBuilder, spawn_on_history_until};
pub use fixtures::{
    ROOT_ORG_ID, disabled_auth_settings, install_plugin, seed_user_with_permissions,
    seed_user_with_permissions_and_id, set_module, template_count,
};
