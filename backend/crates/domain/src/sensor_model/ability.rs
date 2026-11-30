//! Measured quantities ("abilities") of sensor models. The core declares only
//! what a device reports about itself; modules declare what they evaluate.

use std::{collections::BTreeMap, fmt, str::FromStr};

use crate::shared::{error::ValidationError, key::validate_key};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SensorAbilityUnit {
    Percent,
    Centibar,
    Ohm,
    Celsius,
    Volt,
    Centimeter,
}

impl SensorAbilityUnit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Percent => "percent",
            Self::Centibar => "centibar",
            Self::Ohm => "ohm",
            Self::Celsius => "celsius",
            Self::Volt => "volt",
            Self::Centimeter => "centimeter",
        }
    }
}

impl FromStr for SensorAbilityUnit {
    type Err = UnknownUnit;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "percent" => Ok(Self::Percent),
            "centibar" => Ok(Self::Centibar),
            "ohm" => Ok(Self::Ohm),
            "celsius" => Ok(Self::Celsius),
            "volt" => Ok(Self::Volt),
            "centimeter" => Ok(Self::Centimeter),
            other => Err(UnknownUnit(other.to_owned())),
        }
    }
}

impl fmt::Display for SensorAbilityUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
#[error("unknown sensor ability unit: {0}")]
pub struct UnknownUnit(pub String);

/// Owned rather than `&'static str`: a stored ability no registered module
/// declares must still be read back and returned unchanged.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbilityKey(String);

impl AbilityKey {
    const FIELD: &'static str = "sensor_ability.key";

    pub fn new(value: &str) -> Result<Self, ValidationError> {
        validate_key(Self::FIELD, value)?;
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for AbilityKey {
    type Err = ValidationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl fmt::Display for AbilityKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl PartialEq<str> for AbilityKey {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

/// Inclusive bounds of one ability in its declared unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AbilityRange {
    pub min: f64,
    pub max: f64,
}

/// What the declaring side knows about one ability. `None` disables the
/// matching plausibility rule.
#[derive(Debug, Clone, PartialEq)]
pub struct AbilitySpec {
    pub key: AbilityKey,
    pub unit: SensorAbilityUnit,
    /// Physically or device-technically possible values.
    pub range: Option<AbilityRange>,
    /// Largest change per hour still considered real.
    pub jump_limit_per_hour: Option<f64>,
    /// Uplinks carrying this ability count towards the defect streak; a
    /// device value such as the battery alone never makes a reading usable.
    pub counts_for_defect_streak: bool,
}

/// Abilities a device reports about itself, independent of any module.
pub fn core_abilities() -> Vec<AbilitySpec> {
    let key = |k: &str| AbilityKey::new(k).expect("static ability key is valid");
    vec![
        AbilitySpec {
            key: key("battery"),
            unit: SensorAbilityUnit::Volt,
            range: Some(AbilityRange {
                min: 0.0,
                max: 20.0,
            }),
            // A battery swap resets the voltage; any limit would be noise.
            jump_limit_per_hour: None,
            counts_for_defect_streak: false,
        },
        AbilitySpec {
            key: key("temperature"),
            unit: SensorAbilityUnit::Celsius,
            range: Some(AbilityRange {
                min: -40.0,
                max: 80.0,
            }),
            jump_limit_per_hour: Some(15.0),
            counts_for_defect_streak: false,
        },
        AbilitySpec {
            key: key("humidity"),
            unit: SensorAbilityUnit::Percent,
            range: Some(AbilityRange {
                min: 0.0,
                max: 100.0,
            }),
            jump_limit_per_hour: Some(60.0),
            counts_for_defect_streak: false,
        },
    ]
}

/// Every ability the core and the registered modules declare.
#[derive(Debug, Clone, Default)]
pub struct AbilityCatalog {
    abilities: BTreeMap<AbilityKey, AbilitySpec>,
}

impl AbilityCatalog {
    /// `declared` comes from the modules; the core's own abilities are added
    /// here, so a module cannot redeclare them.
    pub fn new(declared: impl IntoIterator<Item = AbilitySpec>) -> Result<Self, ValidationError> {
        let mut abilities = BTreeMap::new();
        for spec in core_abilities().into_iter().chain(declared) {
            if let Some(range) = spec.range
                && (range.min.is_nan() || range.max.is_nan() || range.min > range.max)
            {
                return Err(ValidationError::InvalidFormat {
                    field: AbilityKey::FIELD,
                    reason: format!("ability '{}' has an empty range", spec.key),
                });
            }
            if abilities.contains_key(&spec.key) {
                return Err(ValidationError::InvalidFormat {
                    field: AbilityKey::FIELD,
                    reason: format!("ability '{}' is declared twice", spec.key),
                });
            }
            abilities.insert(spec.key.clone(), spec);
        }
        Ok(Self { abilities })
    }

    /// Only the core's own abilities.
    pub fn core() -> Self {
        Self::new([]).expect("core abilities are consistent")
    }

    pub fn spec(&self, key: &AbilityKey) -> Option<&AbilitySpec> {
        self.abilities.get(key)
    }

    /// The rules for a stored ability apply only in the unit they were
    /// declared for; a stored ability in another unit is left unchecked.
    pub fn rules_for(&self, ability: &SensorAbility) -> Option<&AbilitySpec> {
        self.spec(&ability.key).filter(|s| s.unit == ability.unit)
    }

    pub fn counts_for_defect_streak(&self, key: &AbilityKey) -> bool {
        self.spec(key).is_some_and(|s| s.counts_for_defect_streak)
    }

    pub fn defect_streak_abilities(&self) -> impl Iterator<Item = &AbilityKey> {
        self.abilities
            .values()
            .filter(|s| s.counts_for_defect_streak)
            .map(|s| &s.key)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorAbility {
    pub id: uuid::Uuid,
    pub key: AbilityKey,
    pub unit: SensorAbilityUnit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorModelAbility {
    pub id: uuid::Uuid,
    pub ability: SensorAbility,
    pub depth_cm: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(key: &str, unit: SensorAbilityUnit, streak: bool) -> AbilitySpec {
        AbilitySpec {
            key: AbilityKey::new(key).unwrap(),
            unit,
            range: None,
            jump_limit_per_hour: None,
            counts_for_defect_streak: streak,
        }
    }

    #[test]
    fn unit_roundtrip() {
        for u in [
            SensorAbilityUnit::Percent,
            SensorAbilityUnit::Centibar,
            SensorAbilityUnit::Ohm,
            SensorAbilityUnit::Celsius,
            SensorAbilityUnit::Volt,
            SensorAbilityUnit::Centimeter,
        ] {
            assert_eq!(u.as_str().parse::<SensorAbilityUnit>().unwrap(), u);
        }
        assert!("furlong".parse::<SensorAbilityUnit>().is_err());
    }

    #[test]
    fn ability_key_rejects_malformed_values() {
        assert!(AbilityKey::new("salinity").is_ok());
        assert!(AbilityKey::new("Salinity").is_err());
        assert!(AbilityKey::new("").is_err());
    }

    #[test]
    fn the_core_declares_only_device_abilities() {
        let catalog = AbilityCatalog::core();
        let keys: Vec<_> = core_abilities().into_iter().map(|s| s.key).collect();
        assert_eq!(
            keys.iter().map(AbilityKey::as_str).collect::<Vec<_>>(),
            ["battery", "temperature", "humidity"]
        );
        assert_eq!(catalog.defect_streak_abilities().count(), 0);
    }

    #[test]
    fn module_abilities_join_the_catalog() {
        let catalog =
            AbilityCatalog::new([spec("salinity", SensorAbilityUnit::Percent, true)]).unwrap();
        let salinity = AbilityKey::new("salinity").unwrap();
        assert!(catalog.spec(&salinity).is_some());
        assert!(catalog.counts_for_defect_streak(&salinity));
        assert_eq!(
            catalog.defect_streak_abilities().collect::<Vec<_>>(),
            [&salinity]
        );
    }

    #[test]
    fn an_ability_declared_twice_is_refused() {
        let twice = [
            spec("salinity", SensorAbilityUnit::Percent, true),
            spec("salinity", SensorAbilityUnit::Percent, false),
        ];
        assert!(AbilityCatalog::new(twice).is_err());
    }

    #[test]
    fn a_module_cannot_redeclare_a_core_ability() {
        assert!(AbilityCatalog::new([spec("battery", SensorAbilityUnit::Volt, true)]).is_err());
    }

    #[test]
    fn an_empty_range_is_refused() {
        let mut inverted = spec("salinity", SensorAbilityUnit::Percent, false);
        inverted.range = Some(AbilityRange {
            min: 10.0,
            max: 0.0,
        });
        assert!(AbilityCatalog::new([inverted]).is_err());
    }

    #[test]
    fn rules_apply_only_in_the_declared_unit() {
        let catalog = AbilityCatalog::core();
        let stored = |unit| SensorAbility {
            id: uuid::Uuid::now_v7(),
            key: AbilityKey::new("battery").unwrap(),
            unit,
        };
        assert!(
            catalog
                .rules_for(&stored(SensorAbilityUnit::Volt))
                .is_some()
        );
        assert!(
            catalog
                .rules_for(&stored(SensorAbilityUnit::Percent))
                .is_none()
        );
    }

    #[test]
    fn an_undeclared_ability_has_no_rules() {
        let catalog = AbilityCatalog::core();
        let stored = SensorAbility {
            id: uuid::Uuid::now_v7(),
            key: AbilityKey::new("salinity").unwrap(),
            unit: SensorAbilityUnit::Percent,
        };
        assert!(catalog.rules_for(&stored).is_none());
        assert!(!catalog.counts_for_defect_streak(&stored.key));
    }
}
