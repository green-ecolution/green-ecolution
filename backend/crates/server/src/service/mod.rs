pub mod authorization;
pub mod comment_service;
pub mod dashboard_registry;
pub mod dashboard_service;
pub mod event_bus;
pub mod module_access;
pub mod module_activation_service;
pub mod module_settings;
pub mod navigation_service;
pub mod operation_execution_service;
pub mod operation_plan_service;
pub(crate) mod org_chain;
pub mod organization_service;
pub mod planning;
pub mod plugin_proxy_policy;
pub mod plugin_proxy_service;
pub mod plugin_sensor_ingest_service;
pub mod plugin_service;
pub mod plugin_view_ticket_service;
pub mod region_service;
pub mod role_service;
pub mod role_templates;
pub mod sensor_parsers;
pub mod sensor_service;
pub mod settings_service;
pub mod start_point_service;
pub mod statistics_registry;
pub mod target_lifecycle;
pub mod targets;
pub mod user_service;
pub mod vehicle_service;

pub(crate) use module_kit::error::*;

/// A stand-in module resource: the core's unit tests run without any module crate.
#[cfg(test)]
pub(crate) mod test_resources {
    use domain::authorization::{ResourceCatalog, ResourceKey};

    pub const WIDGET: ResourceKey = ResourceKey::declare("widget");

    pub fn catalog() -> ResourceCatalog {
        ResourceCatalog::new([WIDGET]).unwrap()
    }
}
