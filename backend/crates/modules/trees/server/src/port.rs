use std::sync::Arc;

use domain::{Id, RepositoryError, module::ModuleKey, organization::Organization};
use module_kit::error::{ModuleErrorKind, ServiceError};
use trees_domain::{
    port::{RefusalKind, TreeCommandError, TreeCommands, TreeDirectory},
    tree::{Tree, TreeReader},
};

use crate::{error::TreesError, service::tree_service::TreeService};

/// Read-only, so every task shares one and may hold it in event handlers.
pub struct TreeDirectoryAdapter {
    trees: Arc<dyn TreeReader>,
}

impl TreeDirectoryAdapter {
    pub fn new(trees: Arc<dyn TreeReader>) -> Self {
        Self { trees }
    }
}

#[async_trait::async_trait]
impl TreeDirectory for TreeDirectoryAdapter {
    async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<Tree>, RepositoryError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.trees.by_ids(ids).await
    }
}

/// Bound to the task that fetched it, so that task is not asked about its own change.
pub struct TreeCommandsAdapter {
    trees: Arc<TreeService>,
    task: ModuleKey,
}

impl TreeCommandsAdapter {
    pub fn new(trees: Arc<TreeService>, task: ModuleKey) -> Self {
        Self { trees, task }
    }
}

#[async_trait::async_trait]
impl TreeCommands for TreeCommandsAdapter {
    async fn transfer(
        &self,
        ids: &[Id<Tree>],
        to: Id<Organization>,
    ) -> Result<(), TreeCommandError> {
        for id in ids {
            self.trees
                .transfer_as(*id, to, Some(&self.task))
                .await
                .map_err(command_error)?;
        }
        Ok(())
    }
}

fn command_error(err: TreesError) -> TreeCommandError {
    match ServiceError::from(err) {
        ServiceError::Repository(e) => TreeCommandError::Repository(e),
        ServiceError::Module {
            kind,
            code,
            message,
        } => TreeCommandError::Refused {
            kind: match kind {
                ModuleErrorKind::Conflict => RefusalKind::Conflict,
                ModuleErrorKind::Unprocessable => RefusalKind::Unprocessable,
            },
            code,
            message,
        },
        other => TreeCommandError::Repository(RepositoryError::Internal(other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vetoed_change_keeps_its_kind_and_code() {
        let err = command_error(TreesError::Core(ServiceError::Module {
            kind: ModuleErrorKind::Conflict,
            code: "chore.item.in_crew",
            message: "busy".into(),
        }));
        assert!(matches!(
            err,
            TreeCommandError::Refused {
                kind: RefusalKind::Conflict,
                code: "chore.item.in_crew",
                ..
            }
        ));
        let err = command_error(TreesError::NotYetPlanted);
        assert!(matches!(
            err,
            TreeCommandError::Refused {
                kind: RefusalKind::Unprocessable,
                code: "trees.tree.not_yet_planted",
                ..
            }
        ));
    }

    #[test]
    fn a_missing_tree_stays_a_repository_error() {
        let err = command_error(TreesError::Core(RepositoryError::NotFound.into()));
        assert!(matches!(
            err,
            TreeCommandError::Repository(RepositoryError::NotFound)
        ));
    }
}
