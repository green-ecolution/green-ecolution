use std::sync::Arc;

use chrono::Utc;

use domain::{
    Id,
    events::{DomainEvent, SensorDataReceivedPayload},
    sensor::SensorReadingReader,
};
use irrigation_domain::{
    cluster::{SoilCondition, TreeClusterReader},
    sensor::{self, SOIL_MOISTURE, VolumetricReading},
    tree::TreeError,
    tree_state::{TreeState, TreeStateReader, TreeStateWriter},
    watering_status::WateringStatus,
};
use module_kit::events::{EventHandler, EventHandlerError};
use trees_domain::{is_tree, port::TreeDirectory};

use crate::states::state_of;

/// Turns each `SensorDataReceived` event into a fresh watering-status decision
/// on the tree the sensor is attached to.
pub struct TreeWateringFromSensorHandler {
    trees: Arc<dyn TreeDirectory>,
    states: Arc<dyn TreeStateReader>,
    state_writer: Arc<dyn TreeStateWriter>,
    cluster_reader: Arc<dyn TreeClusterReader>,
    reading_reader: Arc<dyn SensorReadingReader>,
}

impl TreeWateringFromSensorHandler {
    pub fn new(
        trees: Arc<dyn TreeDirectory>,
        states: Arc<dyn TreeStateReader>,
        state_writer: Arc<dyn TreeStateWriter>,
        cluster_reader: Arc<dyn TreeClusterReader>,
        reading_reader: Arc<dyn SensorReadingReader>,
    ) -> Self {
        Self {
            trees,
            states,
            state_writer,
            cluster_reader,
            reading_reader,
        }
    }

    async fn handle_inner(
        &self,
        payload: &SensorDataReceivedPayload,
    ) -> Result<Vec<DomainEvent>, EventHandlerError> {
        let Some(target) = payload.target.as_ref().filter(|t| is_tree(t)) else {
            return Ok(vec![]);
        };
        let id = Id::new(target.id);
        let Some(tree) = self.trees.by_ids(&[id]).await?.pop() else {
            return Ok(vec![]);
        };
        let mut state = state_of(self.states.as_ref(), id).await?;

        let watermarks = sensor::watermarks(&payload.readings);
        let outcome = if !watermarks.is_empty() {
            TreeState::status_from_watermarks(tree.planting_year, &watermarks, Utc::now())
        } else if payload.readings_of(SOIL_MOISTURE).next().is_some() {
            let Some(cluster_id) = state.cluster_id() else {
                tracing::debug!("skipping volumetric status; tree has no cluster");
                return Ok(vec![]);
            };
            let soil = self
                .cluster_reader
                .by_id(cluster_id)
                .await?
                .soil_condition
                .unwrap_or(SoilCondition::Unknown);
            let readings: Vec<VolumetricReading> = self
                .reading_reader
                .latest_values(&payload.sensor_id, &sensor::soil_moisture())
                .await?
                .into_iter()
                .map(VolumetricReading::from)
                .collect();
            TreeState::status_from_volumetric(tree.planting_year, &readings, soil, Utc::now())
        } else {
            return Ok(vec![]);
        };

        let new_status = match outcome {
            Ok(s) => s,
            // No calibration applies, so a stored status can never be refreshed.
            // A tree still in the future has no soil to measure at all.
            Err(
                TreeError::UncalibratedSoil
                | TreeError::BeyondMonitoring
                | TreeError::NotYetPlanted,
            ) => WateringStatus::Unknown,
            Err(e) => {
                tracing::debug!(error = %e, "skipping tree watering update; calibration rejected payload");
                return Ok(vec![]);
            }
        };
        let events = state.record_watering_status(new_status);
        if events.is_empty() {
            return Ok(vec![]);
        }
        self.state_writer.save_status(&state).await?;
        Ok(events)
    }
}

#[async_trait::async_trait]
impl EventHandler for TreeWateringFromSensorHandler {
    fn name(&self) -> &str {
        "tree_watering_from_sensor"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        let DomainEvent::SensorDataReceived(payload) = event else {
            return Ok(vec![]);
        };
        self.handle_inner(payload).await
    }
}
