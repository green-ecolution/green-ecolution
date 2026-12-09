use std::sync::Arc;

use domain::{Id, events::DomainEvent, region::RegionReader};
use irrigation_domain::{
    cluster::{TreeCluster, TreeClusterReader, TreeClusterWriter},
    events::IrrigationEvent,
    tree_state::TreeStateReader,
};
use module_kit::events::{EventHandler, EventHandlerError};
use trees_domain::{events::TreeRelocated, port::TreeDirectory};

pub struct ClusterRecalculationHandler {
    cluster_reader: Arc<dyn TreeClusterReader>,
    cluster_writer: Arc<dyn TreeClusterWriter>,
    trees: Arc<dyn TreeDirectory>,
    states: Arc<dyn TreeStateReader>,
    region_reader: Arc<dyn RegionReader>,
}

impl ClusterRecalculationHandler {
    pub fn new(
        cluster_reader: Arc<dyn TreeClusterReader>,
        cluster_writer: Arc<dyn TreeClusterWriter>,
        trees: Arc<dyn TreeDirectory>,
        states: Arc<dyn TreeStateReader>,
        region_reader: Arc<dyn RegionReader>,
    ) -> Self {
        Self {
            cluster_reader,
            cluster_writer,
            trees,
            states,
            region_reader,
        }
    }

    async fn affected_cluster_ids(
        &self,
        event: &DomainEvent,
    ) -> Result<Vec<Id<TreeCluster>>, EventHandlerError> {
        if let Some(TreeRelocated { tree_id }) = TreeRelocated::from_domain(event) {
            return Ok(self
                .states
                .by_ids(&[*tree_id])
                .await?
                .into_iter()
                .filter_map(|s| s.cluster_id())
                .collect());
        }
        Ok(match IrrigationEvent::from_domain(event) {
            Some(IrrigationEvent::TreeMovedBetweenClusters { from, to, .. }) => {
                let mut ids: Vec<_> = [*from, *to].into_iter().flatten().collect();
                ids.dedup();
                ids
            }
            Some(IrrigationEvent::ClusterTreesChanged { cluster_id }) => vec![*cluster_id],
            _ => vec![],
        })
    }
}

#[async_trait::async_trait]
impl EventHandler for ClusterRecalculationHandler {
    fn name(&self) -> &str {
        "cluster_recalculation"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        for cluster_id in self.affected_cluster_ids(event).await? {
            let mut cluster = match self.cluster_reader.by_id(cluster_id).await {
                Ok(c) => c,
                Err(e) => {
                    tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping cluster recalc; load failed");
                    continue;
                }
            };

            let trees = match self.trees.by_ids(&cluster.tree_ids).await {
                Ok(t) => t,
                Err(e) => {
                    tracing::warn!(error = %e, cluster.id = %cluster_id, "skipping cluster recalc; tree load failed");
                    continue;
                }
            };
            let coords: Vec<_> = trees.iter().map(|t| t.coordinate).collect();
            cluster.recalculate_centroid(&coords);

            let region_id = match cluster.coordinates() {
                Some(center) => match self.region_reader.by_point(center).await {
                    Ok(r) => r.map(|r| r.id),
                    Err(e) => {
                        tracing::warn!(error = %e, cluster.id = %cluster_id, "region lookup failed; clearing region");
                        None
                    }
                },
                None => None,
            };
            cluster.assign_region(region_id);

            self.cluster_writer.save_without_members(&cluster).await?;
            self.cluster_writer.refresh_boundary(cluster_id).await?;
        }
        Ok(vec![])
    }
}
