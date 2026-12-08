use async_trait::async_trait;

use domain::{Id, RepositoryError, organization::Organization};

use crate::tree::Tree;

/// What task modules may ask of the inventory: trees by id.
#[async_trait]
pub trait TreeDirectory: Send + Sync {
    /// Unknown ids are left out.
    async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<Tree>, RepositoryError>;
}

#[derive(Debug, thiserror::Error)]
pub enum TreeCommandError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    /// A module vetoed the change; `code` is that module's stable error code.
    #[error("{message}")]
    Refused { code: &'static str, message: String },
}

/// What task modules may change in the inventory. The trees server provides it
/// per calling module (`provide_for`), so that module is not asked about its
/// own change.
#[async_trait]
pub trait TreeCommands: Send + Sync {
    /// Moves the trees to another organization, all or none.
    async fn transfer(
        &self,
        ids: &[Id<Tree>],
        to: Id<Organization>,
    ) -> Result<(), TreeCommandError>;
}
