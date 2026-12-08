use std::sync::Arc;

use bins_domain::{
    bin::{Bin, BinReader},
    port::BinDirectory,
};
use domain::{Id, RepositoryError};

/// Read-only, so every task shares one and may hold it in event handlers.
pub struct BinDirectoryAdapter {
    bins: Arc<dyn BinReader>,
}

impl BinDirectoryAdapter {
    pub fn new(bins: Arc<dyn BinReader>) -> Self {
        Self { bins }
    }
}

#[async_trait::async_trait]
impl BinDirectory for BinDirectoryAdapter {
    async fn by_ids(&self, ids: &[Id<Bin>]) -> Result<Vec<Bin>, RepositoryError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.bins.by_ids(ids).await
    }
}
