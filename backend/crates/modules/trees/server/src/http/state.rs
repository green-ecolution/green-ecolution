use std::sync::Arc;

use module_kit::{
    access::ObjectAccess,
    http::plugin::PluginAuthenticator,
    list::{contributed::ObjectFilters, contributed_sort::ObjectSorts},
    ports::SensorPort,
};

use crate::service::{plugin_ingest_service::PluginIngestService, tree_service::TreeService};

#[derive(Debug, Clone, Copy)]
pub struct NearestTreeLimits {
    pub max_radius_meters: f64,
    pub default_limit: u32,
    pub max_limit: u32,
}

pub struct TreesHttpState {
    pub trees: Arc<TreeService>,
    pub plugin_ingest: Arc<PluginIngestService>,
    pub sensors: Arc<dyn SensorPort>,
    pub trees_access: ObjectAccess,
    pub filters: ObjectFilters,
    pub sorts: ObjectSorts,
    pub plugin_auth: PluginAuthenticator,
    pub nearest_limits: NearestTreeLimits,
}

impl AsRef<PluginAuthenticator> for TreesHttpState {
    fn as_ref(&self) -> &PluginAuthenticator {
        &self.plugin_auth
    }
}
