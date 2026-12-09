use std::sync::Arc;

use chrono::{DateTime, Utc};

use domain::{Id, events::DomainEvent};
use irrigation_domain::{
    cluster::{TreeCluster, TreeClusterReader, TreeClusterWriter},
    tree_state::{TreeStateReader, TreeStateWriter},
};

use crate::states::states_of;
use module_kit::events::{EventHandler, EventHandlerError};

/// Flags the clusters a finished irrigation plan completed, and their trees, as
/// [`irrigation_domain::watering_status::WateringStatus::JustWatered`].
///
/// Only `OperationPlanFinished` triggers this; starting, canceling or failing a
/// plan leaves the status alone. The status is released again by
/// `ClusterService::expire_just_watered` once the grace period passes.
pub struct ClusterJustWateredHandler {
    cluster_reader: Arc<dyn TreeClusterReader>,
    cluster_writer: Arc<dyn TreeClusterWriter>,
    states: Arc<dyn TreeStateReader>,
    state_writer: Arc<dyn TreeStateWriter>,
}

impl ClusterJustWateredHandler {
    pub fn new(
        cluster_reader: Arc<dyn TreeClusterReader>,
        cluster_writer: Arc<dyn TreeClusterWriter>,
        states: Arc<dyn TreeStateReader>,
        state_writer: Arc<dyn TreeStateWriter>,
    ) -> Self {
        Self {
            cluster_reader,
            cluster_writer,
            states,
            state_writer,
        }
    }

    async fn mark_cluster(
        &self,
        cluster_id: Id<TreeCluster>,
        finished_at: DateTime<Utc>,
    ) -> Result<(), EventHandlerError> {
        let mut cluster = self.cluster_reader.by_id(cluster_id).await?;
        for mut state in states_of(self.states.as_ref(), &cluster.tree_ids).await? {
            state.mark_just_watered(finished_at);
            self.state_writer.save_status(&state).await?;
        }

        cluster.mark_just_watered(finished_at);
        self.cluster_writer.save_without_members(&cluster).await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl EventHandler for ClusterJustWateredHandler {
    fn name(&self) -> &str {
        "cluster_just_watered"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        let DomainEvent::OperationPlanFinished {
            module,
            finished_at,
            outcomes,
            ..
        } = event
        else {
            return Ok(vec![]);
        };
        if module.as_str() != crate::KEY {
            return Ok(vec![]);
        }

        let cluster_ids: Vec<Id<TreeCluster>> = outcomes
            .iter()
            .filter(|o| o.completed)
            .map(|o| Id::new(o.stop.value()))
            .collect();
        self.cluster_writer
            .mark_last_watered(&cluster_ids, *finished_at)
            .await?;
        for cluster_id in &cluster_ids {
            if let Err(error) = self.mark_cluster(*cluster_id, *finished_at).await {
                tracing::warn!(%error, cluster.id = %cluster_id, "skipping just-watered update");
            }
        }
        Ok(vec![])
    }
}
