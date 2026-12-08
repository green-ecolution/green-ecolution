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
    Refused {
        kind: RefusalKind,
        code: &'static str,
        message: String,
    },
}

/// How a refusal is answered over HTTP: 409 for `Conflict`, 422 for `Unprocessable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalKind {
    Conflict,
    Unprocessable,
}

/// What task modules may change in the inventory. The trees server provides it
/// per calling module (`provide_for`), so that module is not asked about its
/// own change.
#[async_trait]
pub trait TreeCommands: Send + Sync {
    /// Moves the trees to another organization. Every task is asked about
    /// every tree before the first one moves, so a refusal moves none. The
    /// trees then move one after the other: a storage failure stops the rest
    /// and leaves the trees moved before it moved.
    async fn transfer(
        &self,
        ids: &[Id<Tree>],
        to: Id<Organization>,
    ) -> Result<(), TreeCommandError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_keeps_its_kind_and_code() {
        let err = TreeCommandError::Refused {
            kind: RefusalKind::Unprocessable,
            code: "x.y.z",
            message: "nope".into(),
        };
        assert_eq!(err.to_string(), "nope");
        assert!(matches!(
            err,
            TreeCommandError::Refused {
                kind: RefusalKind::Unprocessable,
                code: "x.y.z",
                ..
            }
        ));
    }
}
