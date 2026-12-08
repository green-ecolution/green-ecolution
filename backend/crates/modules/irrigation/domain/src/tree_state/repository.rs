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

#[async_trait]
pub trait TreeStateWriter: Send + Sync {
    /// Upserts the state columns only; the tree's master data is never touched.
    async fn save(&self, state: &TreeState) -> Result<(), RepositoryError>;
    /// Makes `ids` exactly the members of `cluster`: listed trees join it, former members not listed leave it.
    async fn set_cluster_members(
        &self,
        cluster: Id<TreeCluster>,
        ids: &[Id<Tree>],
    ) -> Result<(), RepositoryError>;
}
