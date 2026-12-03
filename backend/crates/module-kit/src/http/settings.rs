use serde::Serialize;

use domain::settings::Patch;

use crate::error::ServiceError;

/// One value as the settings screen needs it: what is in force, and what would
/// be in force without the organization's own value.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SettingField<T> {
    pub value: T,
    pub inherited_value: T,
}

pub fn field<T>(value: T, inherited_value: T) -> SettingField<T> {
    SettingField {
        value,
        inherited_value,
    }
}

pub fn patch<T, U>(
    raw: Option<T>,
    build: impl FnOnce(T) -> Result<U, ServiceError>,
) -> Result<Patch<U>, ServiceError> {
    Ok(raw
        .map(build)
        .transpose()?
        .map_or(Patch::Unchanged, Patch::Set))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_serializes_the_value_and_what_would_be_inherited() {
        let body = serde_json::to_value(field(120.0, 80.0)).unwrap();
        assert_eq!(
            body,
            serde_json::json!({ "value": 120.0, "inherited_value": 80.0 })
        );
    }
}
