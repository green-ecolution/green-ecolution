//! Clusters as targets the core can point at.

use std::{collections::HashMap, sync::Arc};

use domain::{
    Id, RepositoryError,
    organization::Organization,
    shared::coordinates::Coordinate,
    target::{TargetCatalog, TargetError, TargetKindSpec, TargetPurpose, TargetRef},
};
use irrigation_domain::cluster::{TreeCluster, TreeClusterReader};

use super::{KEY, resources};

pub const CLUSTER_KIND: &str = "cluster";

const KINDS: [TargetKindSpec; 1] = [TargetKindSpec {
    kind: CLUSTER_KIND,
    accepts_sensors: false,
    commentable: true,
    resource: resources::TREE_CLUSTER,
}];

pub fn cluster_target(id: Id<TreeCluster>) -> TargetRef {
    TargetRef::new(KEY, CLUSTER_KIND, id.value()).expect("static keys are valid")
}

fn is_cluster(target: &TargetRef) -> bool {
    target.module.as_str() == KEY && target.kind.as_str() == CLUSTER_KIND
}

pub struct IrrigationTargets {
    clusters: Arc<dyn TreeClusterReader>,
}

impl IrrigationTargets {
    pub fn new(clusters: Arc<dyn TreeClusterReader>) -> Self {
        Self { clusters }
    }

    async fn clusters_of(
        &self,
        targets: &[TargetRef],
    ) -> Result<Vec<TreeCluster>, RepositoryError> {
        let ids: Vec<Id<TreeCluster>> = targets
            .iter()
            .filter(|t| is_cluster(t))
            .map(|t| Id::new(t.id))
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.clusters.by_ids(&ids).await
    }
}

#[async_trait::async_trait]
impl TargetCatalog for IrrigationTargets {
    fn kinds(&self) -> &'static [TargetKindSpec] {
        &KINDS
    }

    async fn admit(
        &self,
        target: &TargetRef,
        _purpose: TargetPurpose,
    ) -> Result<Id<Organization>, TargetError> {
        match target.kind.as_str() {
            CLUSTER_KIND => Ok(self
                .clusters
                .by_id(Id::new(target.id))
                .await
                .map_err(not_found)?
                .organization_id()),
            _ => Err(TargetError::NotFound),
        }
    }

    async fn locate(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, Coordinate>, RepositoryError> {
        let mut out = HashMap::new();
        for cluster in self.clusters_of(targets).await? {
            if let Some(coordinate) = cluster.coordinates() {
                out.insert(cluster_target(cluster.id), coordinate);
            }
        }
        Ok(out)
    }

    async fn label(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, String>, RepositoryError> {
        Ok(self
            .clusters_of(targets)
            .await?
            .into_iter()
            .map(|c| (cluster_target(c.id), c.name.as_str().to_owned()))
            .collect())
    }
}

fn not_found(e: RepositoryError) -> TargetError {
    match e {
        RepositoryError::NotFound => TargetError::NotFound,
        e => TargetError::Repository(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn cluster_target_uses_the_irrigation_keys() {
        let id = Uuid::now_v7();
        let target = cluster_target(Id::new(id));
        assert_eq!(target.module.as_str(), "irrigation");
        assert_eq!(target.kind.as_str(), "cluster");
        assert_eq!(target.id, id);
        assert!(!trees_domain::is_tree(&target));
    }

    #[test]
    fn clusters_take_comments_but_no_sensors() {
        let cluster = KINDS.iter().find(|k| k.kind == CLUSTER_KIND).unwrap();
        assert!(cluster.allows(TargetPurpose::Comment) && !cluster.allows(TargetPurpose::Sensor));
        assert_eq!(KINDS.len(), 1);
    }
}
