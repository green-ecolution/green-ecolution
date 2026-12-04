use std::sync::Arc;

use domain::region::RegionReader;

use crate::service::{
    cluster_service::ClusterService, evaluation_service::EvaluationService,
    plugin_ingest_service::PluginIngestService, sensor_overview::IrrigationSensorService,
    tree_service::TreeService,
};
use module_kit::{
    access::ObjectAccess,
    http::plugin::PluginAuthenticator,
    ports::{PlanPort, SensorPort},
};

#[derive(Debug, Clone, Copy)]
pub struct NearestTreeLimits {
    pub max_radius_meters: f64,
    pub default_limit: u32,
    pub max_limit: u32,
}

pub struct IrrigationHttpState {
    pub trees: Arc<TreeService>,
    pub clusters: Arc<ClusterService>,
    pub evaluation: Arc<EvaluationService>,
    pub plugin_ingest: Arc<PluginIngestService>,
    pub sensor_overview: Arc<IrrigationSensorService>,
    pub sensors: Arc<dyn SensorPort>,
    pub plans: Arc<dyn PlanPort>,
    pub regions: Arc<dyn RegionReader>,
    pub trees_access: ObjectAccess,
    pub clusters_access: ObjectAccess,
    pub sensors_access: ObjectAccess,
    pub plans_access: ObjectAccess,
    pub vehicles_access: ObjectAccess,
    pub plugin_auth: PluginAuthenticator,
    pub nearest_tree_limits: NearestTreeLimits,
}

impl AsRef<PluginAuthenticator> for IrrigationHttpState {
    fn as_ref(&self) -> &PluginAuthenticator {
        &self.plugin_auth
    }
}
