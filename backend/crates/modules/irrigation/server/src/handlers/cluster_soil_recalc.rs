use std::sync::Arc;

use chrono::Utc;

use domain::{events::DomainEvent, sensor::SensorReadingReader};
use irrigation_domain::{
    cluster::{SoilCondition, TreeClusterReader},
    events::IrrigationEvent,
    sensor::{self, VolumetricReading},
    tree::TreeError,
    tree_state::{TreeState, TreeStateReader, TreeStateWriter},
    watering_status::WateringStatus,
};
use module_kit::events::{EventHandler, EventHandlerError};
use trees_domain::port::TreeDirectory;

use crate::{infra::pg_tree_state::TreeSensors, states::states_of};

/// Recomputes the volumetric watering status of every tree in a cluster
/// when the cluster's `soil_condition` changes.
///
/// Each tree with a sensor gets a fresh status from the latest stored moisture
/// reading under the new soil type. Trees without a sensor, or whose payload the
/// calibration cannot score at all, are skipped; a scorable payload under an
/// `Unknown` soil type falls back to `WateringStatus::Unknown`. The bus chains
/// the resulting `TreeWateringStatusChanged` events into the cluster-status
/// aggregator.
pub struct ClusterSoilRecalcHandler {
    trees: Arc<dyn TreeDirectory>,
    states: Arc<dyn TreeStateReader>,
    state_writer: Arc<dyn TreeStateWriter>,
    sensors: Arc<dyn TreeSensors>,
    cluster_reader: Arc<dyn TreeClusterReader>,
    reading_reader: Arc<dyn SensorReadingReader>,
}

impl ClusterSoilRecalcHandler {
    pub fn new(
        trees: Arc<dyn TreeDirectory>,
        states: Arc<dyn TreeStateReader>,
        state_writer: Arc<dyn TreeStateWriter>,
        sensors: Arc<dyn TreeSensors>,
        cluster_reader: Arc<dyn TreeClusterReader>,
        reading_reader: Arc<dyn SensorReadingReader>,
    ) -> Self {
        Self {
            trees,
            states,
            state_writer,
            sensors,
            cluster_reader,
            reading_reader,
        }
    }
}

#[async_trait::async_trait]
impl EventHandler for ClusterSoilRecalcHandler {
    fn name(&self) -> &str {
        "cluster_soil_recalc"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        let Some(IrrigationEvent::ClusterSoilConditionChanged { cluster_id }) =
            IrrigationEvent::from_domain(event)
        else {
            return Ok(vec![]);
        };

        let cluster = match self.cluster_reader.by_id(*cluster_id).await {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping soil recalc; cluster load failed");
                return Ok(vec![]);
            }
        };

        let soil = cluster.soil_condition.unwrap_or(SoilCondition::Unknown);
        let trees = match self.trees.by_ids(&cluster.tree_ids).await {
            Ok(t) => t,
            Err(e) => {
                tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping soil recalc; tree load failed");
                return Ok(vec![]);
            }
        };

        let states = match states_of(self.states.as_ref(), &cluster.tree_ids).await {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping soil recalc; state load failed");
                return Ok(vec![]);
            }
        };
        let planting_years: std::collections::HashMap<_, _> =
            trees.iter().map(|t| (t.id, t.planting_year)).collect();

        let sensors = match self.sensors.sensor_ids(&cluster.tree_ids).await {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping soil recalc; sensor load failed");
                return Ok(vec![]);
            }
        };

        let mut follow_ups = Vec::new();
        for mut state in states {
            let Some(sensor_id) = sensors.get(&state.tree_id) else {
                continue;
            };
            let Some(planting_year) = planting_years.get(&state.tree_id).copied() else {
                continue;
            };
            let readings: Vec<VolumetricReading> = match self
                .reading_reader
                .latest_values(sensor_id, &sensor::soil_moisture())
                .await
            {
                Ok(r) => r.into_iter().map(VolumetricReading::from).collect(),
                Err(e) => {
                    tracing::debug!(error = %e, sensor.id = %sensor_id, "skipping tree; reading fetch failed");
                    continue;
                }
            };
            let new_status = match TreeState::status_from_volumetric(
                planting_year,
                &readings,
                soil,
                Utc::now(),
            ) {
                Ok(s) => s,
                // Without a soil type the stored status is no longer derivable.
                Err(TreeError::UncalibratedSoil) => WateringStatus::Unknown,
                Err(e) => {
                    tracing::debug!(error = %e, sensor.id = %sensor_id, "skipping tree; calibration rejected");
                    continue;
                }
            };
            let evs = state.record_watering_status(new_status);
            if !evs.is_empty() {
                self.state_writer.save_status(&state).await?;
                follow_ups.extend(evs);
            }
        }

        Ok(follow_ups)
    }
}
