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
                .check_transfer_as(*id, to, Some(&self.task))
                .await
                .map_err(command_error)?;
        }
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
    use domain::target::{TargetKind, TargetRef};
    use module_kit::{
        events::NoopEventBus,
        fakes::{FakeActivation, FakeTargets},
        lifecycle::{
            NothingToFinish, ObjectChange, ObjectKindRef, ObjectLifecycle, ObjectParticipant,
            Participant, ParticipantRegistry, Participation, PreparedChange,
        },
    };

    use super::*;
    use crate::service::tree_service::fakes::{Store, tree};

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

    struct Busy(Id<Tree>);

    #[async_trait::async_trait]
    impl ObjectParticipant for Busy {
        async fn check(&self, target: &TargetRef, _: &ObjectChange) -> Result<(), ServiceError> {
            if target.id == self.0.value() {
                return Err(ServiceError::Module {
                    kind: ModuleErrorKind::Conflict,
                    code: "chore.tree.busy",
                    message: "busy".into(),
                });
            }
            Ok(())
        }

        async fn prepare(
            &self,
            _: &TargetRef,
            _: &ObjectChange,
            _: Participation,
        ) -> Result<Box<dyn PreparedChange>, ServiceError> {
            Ok(Box::new(NothingToFinish))
        }
    }

    #[tokio::test]
    async fn a_refusal_for_one_tree_moves_none_of_them() {
        let org = Id::new_v7();
        let (free, busy) = (tree(org), tree(org));
        let store = Arc::new(Store::with(&[&free, &busy]));
        let chore = ModuleKey::new("chore").unwrap();
        let lifecycle = ObjectLifecycle::new(
            Arc::new(FakeTargets::default()),
            Arc::new(FakeActivation::default().active_in(chore.clone(), [org])),
            ParticipantRegistry::installed(vec![Participant {
                object: ObjectKindRef {
                    module: crate::key(),
                    kind: TargetKind::new(trees_domain::TREE_KIND).unwrap(),
                },
                module: chore,
                participant: Arc::new(Busy(busy.id)),
            }]),
            crate::key(),
        );
        let service = Arc::new(TreeService::new(
            store.clone(),
            store.clone(),
            store.clone(),
            lifecycle,
            Arc::new(NoopEventBus),
        ));
        let commands = TreeCommandsAdapter::new(service, ModuleKey::new("other").unwrap());

        let err = commands
            .transfer(&[free.id, busy.id], Id::new_v7())
            .await
            .unwrap_err();

        assert!(matches!(
            err,
            TreeCommandError::Refused {
                code: "chore.tree.busy",
                ..
            }
        ));
        assert_eq!(*store.writes.lock().unwrap(), 0);
        assert!(
            store
                .trees
                .lock()
                .unwrap()
                .iter()
                .all(|t| t.organization_id() == org)
        );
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
