use async_trait::async_trait;

use domain::{Id, RepositoryError};

use crate::bin::Bin;

/// What task modules may ask of the inventory: bins by id.
#[async_trait]
pub trait BinDirectory: Send + Sync {
    async fn by_ids(&self, ids: &[Id<Bin>]) -> Result<Vec<Bin>, RepositoryError>;
}
