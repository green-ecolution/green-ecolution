use std::sync::Arc;

use domain::{Id, events::DomainEvent};
use irrigation_domain::{
    cluster::{TreeCluster, TreeClusterReader, TreeClusterWriter},
    events::IrrigationEvent,
    tree_state::TreeStateReader,
};
use module_kit::events::{EventHandler, EventHandlerError};
use trees_domain::is_tree;

use crate::{infra::pg_tree_state::TreeSensors, states::states_of};

pub struct ClusterStatusAggregatorHandler {
    cluster_reader: Arc<dyn TreeClusterReader>,
    cluster_writer: Arc<dyn TreeClusterWriter>,
    states: Arc<dyn TreeStateReader>,
    sensors: Arc<dyn TreeSensors>,
}

impl ClusterStatusAggregatorHandler {
    pub fn new(
        cluster_reader: Arc<dyn TreeClusterReader>,
        cluster_writer: Arc<dyn TreeClusterWriter>,
        states: Arc<dyn TreeStateReader>,
        sensors: Arc<dyn TreeSensors>,
    ) -> Self {
        Self {
            cluster_reader,
            cluster_writer,
            states,
            sensors,
        }
    }

    async fn affected_cluster_ids(
        &self,
        event: &DomainEvent,
    ) -> Result<Vec<Id<TreeCluster>>, EventHandlerError> {
        Ok(match event {
            DomainEvent::SensorAttached { target, .. }
            | DomainEvent::SensorDetached { target, .. }
                if is_tree(target) =>
            {
                self.states
                    .by_ids(&[Id::new(target.id)])
                    .await?
                    .into_iter()
                    .filter_map(|s| s.cluster_id())
                    .collect()
            }
            _ => match IrrigationEvent::from_domain(event) {
                Some(IrrigationEvent::TreeWateringStatusChanged { cluster_id, .. }) => {
                    cluster_id.iter().copied().collect()
                }
                Some(IrrigationEvent::TreeMovedBetweenClusters { from, to, .. }) => {
                    let mut ids: Vec<_> = [*from, *to].into_iter().flatten().collect();
                    ids.dedup();
                    ids
                }
                Some(IrrigationEvent::ClusterTreesChanged { cluster_id }) => vec![*cluster_id],
                _ => vec![],
            },
        })
    }
}

#[async_trait::async_trait]
impl EventHandler for ClusterStatusAggregatorHandler {
    fn name(&self) -> &str {
        "cluster_status_aggregator"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        for cluster_id in self.affected_cluster_ids(event).await? {
            let mut cluster = match self.cluster_reader.by_id(cluster_id).await {
                Ok(c) => c,
                Err(e) => {
                    tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping cluster status update; load failed");
                    continue;
                }
            };

            let states = match states_of(self.states.as_ref(), &cluster.tree_ids).await {
                Ok(s) => s,
                Err(e) => {
                    tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping cluster status update; state load failed");
                    continue;
                }
            };
            let with_sensor = match self.sensors.sensor_ids(&cluster.tree_ids).await {
                Ok(s) => s,
                Err(e) => {
                    tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping cluster status update; sensor load failed");
                    continue;
                }
            };
            let statuses: Vec<_> = states
                .iter()
                .filter(|s| with_sensor.contains_key(&s.tree_id))
                .map(|s| s.watering_status())
                .collect();

            cluster.recalculate_watering_status(&statuses);
            self.cluster_writer.save_without_members(&cluster).await?;
        }
        Ok(vec![])
    }
}
