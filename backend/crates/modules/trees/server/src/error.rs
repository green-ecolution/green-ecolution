use module_kit::error::{ErrorClass, ModuleError, ModuleErrorKind, ServiceError};
use trees_domain::tree::TreeError;

#[derive(Debug, thiserror::Error)]
pub enum TreesError {
    #[error(transparent)]
    Core(#[from] ServiceError),
    #[error("tree is not planted yet and cannot carry a sensor")]
    NotYetPlanted,
}

impl ModuleError for TreesError {
    fn core(err: ServiceError) -> Self {
        Self::Core(err)
    }

    fn classify(self) -> ErrorClass {
        match self {
            Self::Core(inner) => ErrorClass::Core(inner),
            Self::NotYetPlanted => ErrorClass::Own {
                kind: ModuleErrorKind::Unprocessable,
                code: NOT_YET_PLANTED,
            },
        }
    }
}

pub const NOT_YET_PLANTED: &str = "trees.tree.not_yet_planted";

module_kit::core_error_conversions!(TreesError);

impl From<TreeError> for TreesError {
    fn from(e: TreeError) -> Self {
        match e {
            TreeError::NotYetPlanted => Self::NotYetPlanted,
            TreeError::Validation(v) => Self::Core(ServiceError::Validation(v)),
        }
    }
}

#[cfg(test)]
mod tests {
    use domain::RepositoryError;

    use super::*;

    #[test]
    fn a_tree_not_yet_planted_is_unprocessable_with_its_own_code() {
        let err = ServiceError::from(TreesError::NotYetPlanted);
        assert!(matches!(
            err,
            ServiceError::Module {
                kind: ModuleErrorKind::Unprocessable,
                ..
            }
        ));
        assert_eq!(err.code(), "trees.tree.not_yet_planted");
    }

    #[test]
    fn a_core_error_passes_through_unchanged() {
        let err = ServiceError::from(TreesError::from(RepositoryError::NotFound));
        assert!(matches!(
            err,
            ServiceError::Repository(RepositoryError::NotFound)
        ));
    }
}
