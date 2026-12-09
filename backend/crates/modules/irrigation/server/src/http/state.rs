use std::sync::Arc;

use domain::region::RegionReader;

use crate::infra::pg_tree_state::{ClusterTrees, PgTreeStateRepository};
use crate::service::{
    cluster_service::ClusterService, evaluation_service::EvaluationService,
    sensor_overview::IrrigationSensorService,
};
use module_kit::{
    access::ObjectAccess,
    ports::{PlanPort, SensorPort},
};

pub struct IrrigationHttpState {
    pub cluster_trees: Arc<dyn ClusterTrees>,
    pub tree_states: Arc<PgTreeStateRepository>,
    pub clusters: Arc<ClusterService>,
    pub evaluation: Arc<EvaluationService>,
    pub sensor_overview: Arc<IrrigationSensorService>,
    pub sensors: Arc<dyn SensorPort>,
    pub plans: Arc<dyn PlanPort>,
    pub regions: Arc<dyn RegionReader>,
    pub trees_access: ObjectAccess,
    pub clusters_access: ObjectAccess,
    pub sensors_access: ObjectAccess,
    pub plans_access: ObjectAccess,
    pub vehicles_access: ObjectAccess,
}
