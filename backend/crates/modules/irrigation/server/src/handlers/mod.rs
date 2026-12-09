pub mod cluster_just_watered;
pub mod cluster_recalc;
pub mod cluster_soil_recalc;
pub mod cluster_status;
pub mod sensor_lifecycle;
pub mod tree_watering;

use std::sync::Arc;

use domain::{region::RegionReader, sensor::SensorReadingReader};
use irrigation_domain::{
    cluster::{TreeClusterReader, TreeClusterWriter},
    tree_state::{TreeStateReader, TreeStateWriter},
};
use module_kit::events::EventHandler;
use trees_domain::port::TreeDirectory;

use crate::infra::pg_tree_state::TreeSensors;

pub struct Deps {
    pub trees: Arc<dyn TreeDirectory>,
    pub states: Arc<dyn TreeStateReader>,
    pub state_writer: Arc<dyn TreeStateWriter>,
    pub sensors: Arc<dyn TreeSensors>,
    pub clusters: Arc<dyn TreeClusterReader>,
    pub cluster_writer: Arc<dyn TreeClusterWriter>,
    pub regions: Arc<dyn RegionReader>,
    pub readings: Arc<dyn SensorReadingReader>,
}

pub fn all(deps: Deps) -> Vec<Arc<dyn EventHandler>> {
    let Deps {
        trees,
        states,
        state_writer,
        sensors,
        clusters,
        cluster_writer,
        regions,
        readings,
    } = deps;
    vec![
        Arc::new(cluster_recalc::ClusterRecalculationHandler::new(
            clusters.clone(),
            cluster_writer.clone(),
            trees.clone(),
            states.clone(),
            regions,
        )),
        Arc::new(cluster_soil_recalc::ClusterSoilRecalcHandler::new(
            trees.clone(),
            states.clone(),
            state_writer.clone(),
            sensors.clone(),
            clusters.clone(),
            readings.clone(),
        )),
        Arc::new(cluster_just_watered::ClusterJustWateredHandler::new(
            clusters.clone(),
            cluster_writer.clone(),
            states.clone(),
            state_writer.clone(),
        )),
        Arc::new(cluster_status::ClusterStatusAggregatorHandler::new(
            clusters.clone(),
            cluster_writer,
            states.clone(),
            sensors,
        )),
        Arc::new(tree_watering::TreeWateringFromSensorHandler::new(
            trees,
            states.clone(),
            state_writer.clone(),
            clusters,
            readings,
        )),
        Arc::new(sensor_lifecycle::SensorLifecycle::new(states, state_writer)),
    ]
}
