use module_kit::error::{ErrorClass, ModuleError, ModuleErrorKind, ServiceError};

#[derive(Debug, thiserror::Error)]
pub enum WasteError {
    #[error(transparent)]
    Core(#[from] ServiceError),
    #[error("a waste bin with this number already exists in the organization")]
    NumberTaken,
}

impl ModuleError for WasteError {
    fn core(err: ServiceError) -> Self {
        Self::Core(err)
    }

    fn classify(self) -> ErrorClass {
        match self {
            Self::Core(inner) => ErrorClass::Core(inner),
            Self::NumberTaken => ErrorClass::Own {
                kind: ModuleErrorKind::Conflict,
                code: "waste_bin.number_taken",
            },
        }
    }
}

module_kit::core_error_conversions!(WasteError);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_number_is_a_conflict_with_its_own_code() {
        let err = ServiceError::from(WasteError::NumberTaken);
        assert!(matches!(
            err,
            ServiceError::Module {
                kind: ModuleErrorKind::Conflict,
                ..
            }
        ));
        assert_eq!(err.code(), "waste_bin.number_taken");
    }

    #[test]
    fn a_core_error_passes_through_unchanged() {
        let err = ServiceError::from(WasteError::from(ServiceError::InvalidInput("x".into())));
        assert!(matches!(err, ServiceError::InvalidInput(_)));
    }
}
