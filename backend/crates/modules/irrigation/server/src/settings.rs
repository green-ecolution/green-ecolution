//! Irrigation's settings. The core stores and inherits them down the organization tree.

use domain::shared::error::ValidationError;
use irrigation_domain::settings::{JustWateredTtl, WaterDemand};
use module_kit::settings::{Setting, SettingsDeclaration};

use crate::IrrigationConfig;

pub const WATER_DEMAND: Setting<WaterDemand, f64> =
    Setting::new("water_demand", "l", WaterDemand::new, WaterDemand::liters);
pub const JUST_WATERED_TTL: Setting<JustWateredTtl, i64> = Setting::new(
    "just_watered_ttl_secs",
    "s",
    JustWateredTtl::new,
    JustWateredTtl::seconds,
);

pub fn declaration(config: &IrrigationConfig) -> Result<SettingsDeclaration, ValidationError> {
    SettingsDeclaration::new()
        .field(WATER_DEMAND, WaterDemand::new(config.tree_demand_liters)?)?
        .field(
            JUST_WATERED_TTL,
            JustWateredTtl::new(i64::try_from(config.just_watered_ttl_secs).unwrap_or(i64::MAX))?,
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IrrigationConfig;

    fn config(overrides: &[(&str, &str)]) -> IrrigationConfig {
        let mut builder = config::Config::builder();
        for (k, v) in overrides {
            builder = builder.set_override(*k, *v).unwrap();
        }
        builder.build().unwrap().try_deserialize().unwrap()
    }

    #[test]
    fn the_keys_are_the_ones_the_api_has_always_used() {
        let decl = declaration(&config(&[])).unwrap();
        let keys: Vec<_> = decl.fields().iter().map(|f| (f.key, f.unit)).collect();
        assert_eq!(
            keys,
            vec![("water_demand", "l"), ("just_watered_ttl_secs", "s")]
        );
    }

    #[test]
    fn the_instance_defaults_come_from_the_config() {
        let decl = declaration(&config(&[("tree_demand_liters", "90")])).unwrap();
        assert_eq!(
            decl.get("water_demand").unwrap().default,
            serde_json::json!(90.0)
        );
        assert_eq!(
            decl.get("just_watered_ttl_secs").unwrap().default,
            serde_json::json!(86_400)
        );
    }

    #[test]
    fn an_out_of_range_config_value_is_rejected() {
        let err = declaration(&config(&[("tree_demand_liters", "0")])).unwrap_err();
        assert!(err.to_string().contains("water_demand"), "{err}");
        assert!(declaration(&config(&[("just_watered_ttl_secs", "60")])).is_err());
    }
}
