//! Module identity and activation.
//!
//! A module is a feature area a build ships. The
//! root organization releases it per tenant, the tenant switches it on or
//! off, and every organization below a tenant follows that tenant.

pub mod activation;
pub mod dashboard;
pub mod repository;
pub mod statistics;

use std::fmt;

use crate::shared::{
    error::ValidationError,
    key::{KEY_MAX_LEN, validate_key},
};

pub use activation::{
    ModuleKind, ModuleState, RegisteredModule, ResolvedModule, SwitchHolder, module_state,
    resolve_requirements,
};
pub use dashboard::{
    AttentionItem, DashboardFigure, DashboardProvider, ObjectTotal, Severity, rank_attention,
    rank_by,
};
pub use repository::{ModuleActivationOverview, ModuleActivationReader, ModuleActivationWriter};
pub use statistics::{ModuleCount, ModuleStatistics};

/// Stable identifier of a module. Once shipped it never changes: stored
/// activations and later plan and sensor references carry it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleKey(String);

impl ModuleKey {
    pub const MAX_LEN: usize = KEY_MAX_LEN;
    const FIELD: &'static str = "module.key";

    pub fn new(value: &str) -> Result<Self, ValidationError> {
        validate_key(Self::FIELD, value)?;
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModuleKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_lowercase_identifiers() {
        assert_eq!(ModuleKey::new("alpha").unwrap().as_str(), "alpha");
        assert_eq!(ModuleKey::new("beta_2").unwrap().as_str(), "beta_2");
    }

    #[test]
    fn rejects_empty() {
        assert!(matches!(
            ModuleKey::new(""),
            Err(ValidationError::EmptyString {
                field: "module.key"
            })
        ));
    }

    #[test]
    fn rejects_leading_digit_uppercase_and_dashes() {
        for bad in ["2beta", "Beta", "beta-things", "_beta", "bäta"] {
            assert!(
                matches!(
                    ModuleKey::new(bad),
                    Err(ValidationError::InvalidFormat {
                        field: "module.key",
                        ..
                    })
                ),
                "{bad} must be rejected"
            );
        }
    }

    #[test]
    fn rejects_overlong_keys() {
        let long = "a".repeat(ModuleKey::MAX_LEN + 1);
        assert!(matches!(
            ModuleKey::new(&long),
            Err(ValidationError::TooLong {
                field: "module.key",
                max: 32,
                got: 33
            })
        ));
        assert!(ModuleKey::new(&"a".repeat(ModuleKey::MAX_LEN)).is_ok());
    }
}
