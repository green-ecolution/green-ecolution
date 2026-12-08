use module_kit::error::{ErrorClass, ModuleError, ModuleErrorKind, ServiceError};

#[derive(Debug, thiserror::Error)]
pub enum BinsError {
    #[error(transparent)]
    Core(#[from] ServiceError),
    #[error("a bin with this number already exists in the organization")]
    NumberTaken,
}

impl ModuleError for BinsError {
    fn core(err: ServiceError) -> Self {
        Self::Core(err)
    }

    fn classify(self) -> ErrorClass {
        match self {
            Self::Core(inner) => ErrorClass::Core(inner),
            Self::NumberTaken => ErrorClass::Own {
                kind: ModuleErrorKind::Conflict,
                code: "bins.bin.number_taken",
            },
        }
    }
}

module_kit::core_error_conversions!(BinsError);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_number_is_a_conflict_with_its_own_code() {
        let err = ServiceError::from(BinsError::NumberTaken);
        assert!(matches!(
            err,
            ServiceError::Module {
                kind: ModuleErrorKind::Conflict,
                ..
            }
        ));
        assert_eq!(err.code(), "bins.bin.number_taken");
    }

    #[test]
    fn a_core_error_passes_through_unchanged() {
        let err = ServiceError::from(BinsError::from(ServiceError::InvalidInput("x".into())));
        assert!(matches!(err, ServiceError::InvalidInput(_)));
    }
}
