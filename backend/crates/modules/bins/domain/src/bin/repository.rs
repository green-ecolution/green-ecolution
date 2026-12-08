use async_trait::async_trait;

use domain::{Id, RepositoryError};

use crate::bin::{Bin, BinDraft, BinView};

#[async_trait]
pub trait BinReader: Send + Sync {
    async fn by_id(&self, id: Id<Bin>) -> Result<Bin, RepositoryError>;
    async fn by_ids(&self, ids: &[Id<Bin>]) -> Result<Vec<Bin>, RepositoryError>;
    async fn view_by_id(&self, id: Id<Bin>) -> Result<BinView, RepositoryError>;
}

#[async_trait]
pub trait BinWriter: Send + Sync {
    async fn save_new(&self, draft: BinDraft) -> Result<Bin, RepositoryError>;
    async fn save(&self, bin: &Bin) -> Result<(), RepositoryError>;
    async fn delete(&self, id: Id<Bin>) -> Result<(), RepositoryError>;
}
