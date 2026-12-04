//! Waste's settings. The core stores and inherits them down the organization tree.

use domain::shared::error::ValidationError;
use module_kit::settings::{Setting, SettingsDeclaration};
use waste_domain::settings::FullThreshold;

use crate::WasteConfig;

pub const FULL_THRESHOLD: Setting<FullThreshold, i64> =
    Setting::new("full_threshold", "%", FullThreshold::new, |t| {
        i64::from(t.percent())
    });

pub fn declaration(config: &WasteConfig) -> Result<SettingsDeclaration, ValidationError> {
    SettingsDeclaration::new().field(
        FULL_THRESHOLD,
        FullThreshold::new(i64::from(config.full_threshold_percent))?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_the_one_the_api_has_always_used() {
        let decl = declaration(&WasteConfig {
            full_threshold_percent: 80,
        })
        .unwrap();
        let keys: Vec<_> = decl.fields().iter().map(|f| (f.key, f.unit)).collect();
        assert_eq!(keys, vec![("full_threshold", "%")]);
        assert_eq!(
            decl.get("full_threshold").unwrap().default,
            serde_json::json!(80)
        );
    }

    #[test]
    fn an_out_of_range_config_value_is_rejected() {
        let err = declaration(&WasteConfig {
            full_threshold_percent: 0,
        })
        .unwrap_err();
        assert!(err.to_string().contains("full_threshold"), "{err}");
        assert!(
            declaration(&WasteConfig {
                full_threshold_percent: 101
            })
            .is_err()
        );
    }
}
