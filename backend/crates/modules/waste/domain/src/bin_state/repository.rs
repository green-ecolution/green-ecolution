use async_trait::async_trait;

use bins_domain::bin::Bin;
use domain::{Id, RepositoryError};

use super::BinState;

#[async_trait]
pub trait BinStateReader: Send + Sync {
    /// A bin without a stored state is absent from the result; callers default to `BinState::empty`.
    async fn by_ids(&self, ids: &[Id<Bin>]) -> Result<Vec<BinState>, RepositoryError>;
}

#[async_trait]
pub trait BinStateWriter: Send + Sync {
    /// Upserts the fill measurement only; an older measurement than the stored one is not written.
    async fn save_fill_level(&self, state: &BinState) -> Result<(), RepositoryError>;
    /// Upserts the last emptying only; an earlier time than the stored one is not written.
    async fn save_emptied(&self, state: &BinState) -> Result<(), RepositoryError>;
}
