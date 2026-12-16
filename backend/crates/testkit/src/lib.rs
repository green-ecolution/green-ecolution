//! Integration-test harness: starts the application with a given module list
//! against a fresh Postgres database that carries exactly those modules'
//! migrations.

mod app;
pub mod auth;
mod database;
mod fixtures;
mod routing;
pub mod test_module;

pub use app::{TestApp, TestAppBuilder, history_until, spawn_on_history};
pub use database::empty_database;
pub use fixtures::{
    ROOT_ORG_ID, ScopeOrgs, TBZ_ORG_ID, TBZ_SUB_ORG_ID, child_org, create_vehicle_with,
    disabled_auth_settings, insert_org, insert_org_with_id, insert_sensor_model, insert_tbz_org,
    install_plugin, seed_org_admin, seed_scope_orgs, seed_transfer_orgs, seed_user_in_org,
    seed_user_with_permissions, seed_user_with_permissions_and_id, set_module, switch_module,
    template_count, template_role_id,
};
pub use routing::{
    encoded_line, mock_streamlet, put_status, streamlet_ok, streamlet_ok_without_refill,
    update_body,
};
