use async_trait::async_trait;

use domain::{Id, RepositoryError};
use trees_domain::tree::Tree;

use super::TreeState;
use crate::cluster::TreeCluster;

#[async_trait]
pub trait TreeStateReader: Send + Sync {
    /// A tree without a stored state is absent from the result; callers default to `TreeState::empty`.
    async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<TreeState>, RepositoryError>;
    async fn by_cluster(&self, cluster: Id<TreeCluster>)
    -> Result<Vec<TreeState>, RepositoryError>;
}

/// Status and membership are written apart, so a status handler working on an
/// older read cannot undo a membership change made meanwhile, nor the other way
/// round. Whole member sets are written with the cluster (`TreeClusterWriter::save`).
#[async_trait]
pub trait TreeStateWriter: Send + Sync {
    /// Upserts watering status and last watering; the cluster stays as stored.
    async fn save_status(&self, state: &TreeState) -> Result<(), RepositoryError>;
    /// Takes the tree out of `cluster`. A tree that has left it meanwhile stays
    /// where it is; returns whether this call took it out.
    async fn leave_cluster(
        &self,
        tree: Id<Tree>,
        cluster: Id<TreeCluster>,
    ) -> Result<bool, RepositoryError>;
}
