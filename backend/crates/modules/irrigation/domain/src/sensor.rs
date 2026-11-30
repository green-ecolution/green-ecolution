//! What irrigation measures in the soil, and the reading types its watering
//! status is derived from.

use domain::{
    sensor::data::{DepthValue, Measurement},
    sensor_model::{AbilityKey, AbilityRange, AbilitySpec, SensorAbilityUnit},
};

pub const SOIL_MOISTURE: &str = "soil_moisture";
pub const SOIL_TENSION: &str = "soil_tension";

pub fn soil_moisture() -> AbilityKey {
    AbilityKey::new(SOIL_MOISTURE).expect("static ability key is valid")
}

pub fn soil_tension() -> AbilityKey {
    AbilityKey::new(SOIL_TENSION).expect("static ability key is valid")
}

pub fn abilities() -> Vec<AbilitySpec> {
    vec![
        AbilitySpec {
            key: soil_moisture(),
            unit: SensorAbilityUnit::Percent,
            // Porosity bounds water content: no planting-pit soil, however
            // organic, holds 70 Vol.-%. Set far above the highest value ever
            // measured on site (45.5, from 28.7k readings across 9 sensors,
            // May–Aug 2026) so that a wetter season cannot reach it. See
            // OpenProject #3464.
            range: Some(AbilityRange {
                min: 0.0,
                max: 70.0,
            }),
            // Generous on purpose: a downpour raises soil moisture fast.
            jump_limit_per_hour: Some(40.0),
            counts_for_defect_streak: true,
        },
        AbilitySpec {
            key: soil_tension(),
            unit: SensorAbilityUnit::Centibar,
            // Watermark probes saturate at 239 cb.
            range: Some(AbilityRange {
                min: 0.0,
                max: 239.0,
            }),
            jump_limit_per_hour: Some(200.0),
            counts_for_defect_streak: true,
        },
    ]
}

/// Watermark soil tension at a fixed depth in centimetres, in centibar
/// (kPa), which is what the calibration tables consume.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Watermark {
    pub depth: i32,
    pub centibar: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumetricReading {
    pub depth_cm: i32,
    pub moisture_percent: f64,
}

impl From<DepthValue> for VolumetricReading {
    fn from(v: DepthValue) -> Self {
        Self {
            depth_cm: v.depth_cm,
            moisture_percent: v.value,
        }
    }
}

pub fn watermarks(measurements: &[Measurement]) -> Vec<Watermark> {
    measurements
        .iter()
        .filter(|m| m.ability == *SOIL_TENSION && m.unit == SensorAbilityUnit::Centibar)
        .map(|m| Watermark {
            depth: m.depth_cm,
            // Watermark devices report whole centibar.
            centibar: m.value.round() as i32,
        })
        .collect()
}

pub fn volumetrics(measurements: &[Measurement]) -> Vec<VolumetricReading> {
    measurements
        .iter()
        .filter(|m| m.ability == *SOIL_MOISTURE && m.unit == SensorAbilityUnit::Percent)
        .map(|m| VolumetricReading {
            depth_cm: m.depth_cm,
            moisture_percent: m.value,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone, Utc};
    use domain::sensor::plausibility::{
        PlausibilityIssue, PlausibilityReason, ReadingContext, evaluate,
    };

    fn spec(key: &str) -> AbilitySpec {
        abilities()
            .into_iter()
            .find(|s| s.key == *key)
            .expect("declared")
    }

    fn fresh() -> ReadingContext {
        ReadingContext {
            previous: None,
            recorded_at: Utc.with_ymd_and_hms(2026, 6, 3, 12, 0, 0).unwrap(),
        }
    }

    fn measurement(
        ability: &str,
        depth_cm: i32,
        value: f64,
        unit: SensorAbilityUnit,
    ) -> Measurement {
        Measurement {
            ability: AbilityKey::new(ability).unwrap(),
            depth_cm,
            value,
            unit,
        }
    }

    #[test]
    fn moisture_above_the_porosity_ceiling_is_out_of_range() {
        let moisture = spec(SOIL_MOISTURE);
        assert_eq!(evaluate(&moisture, 70.0, &fresh()), None);
        let issue = evaluate(&moisture, 70.1, &fresh()).expect("no soil holds 70 Vol.-%");
        assert_eq!(issue.reason(), PlausibilityReason::OutOfRange);
    }

    /// Highest value ever measured on site (May–Aug 2026). The ceiling must
    /// stay clear of it, and of the wetter seasons that data does not cover.
    #[test]
    fn the_highest_measured_field_value_stays_plausible() {
        assert_eq!(evaluate(&spec(SOIL_MOISTURE), 45.5, &fresh()), None);
    }

    #[test]
    fn dragino_sentinel_is_out_of_range() {
        assert!(matches!(
            evaluate(&spec(SOIL_MOISTURE), 6553.5, &fresh()),
            Some(PlausibilityIssue::OutOfRange { min, max }) if min == 0.0 && max == 70.0
        ));
    }

    #[test]
    fn a_watering_sized_rise_stays_plausible_but_more_is_flagged() {
        let after = |previous: f64| ReadingContext {
            previous: Some((previous, fresh().recorded_at - Duration::hours(1))),
            ..fresh()
        };
        assert_eq!(evaluate(&spec(SOIL_MOISTURE), 45.0, &after(25.0)), None);
        assert!(matches!(
            evaluate(&spec(SOIL_MOISTURE), 65.0, &after(10.0)),
            Some(PlausibilityIssue::ImplausibleJump { limit, .. }) if limit == 40.0
        ));
    }

    #[test]
    fn watermark_saturation_value_is_plausible() {
        assert_eq!(evaluate(&spec(SOIL_TENSION), 239.0, &fresh()), None);
        assert!(evaluate(&spec(SOIL_TENSION), 240.0, &fresh()).is_some());
    }

    #[test]
    fn both_soil_abilities_count_for_the_defect_streak() {
        assert!(abilities().iter().all(|s| s.counts_for_defect_streak));
    }

    #[test]
    fn readings_are_built_from_the_matching_measurements() {
        let ms = [
            measurement(SOIL_TENSION, 30, 12.0, SensorAbilityUnit::Centibar),
            measurement(SOIL_MOISTURE, 40, 23.5, SensorAbilityUnit::Percent),
            measurement("temperature", 15, 18.0, SensorAbilityUnit::Celsius),
            measurement(SOIL_TENSION, 60, 900.0, SensorAbilityUnit::Ohm),
        ];
        assert_eq!(
            watermarks(&ms),
            [Watermark {
                depth: 30,
                centibar: 12
            }]
        );
        assert_eq!(
            volumetrics(&ms),
            [VolumetricReading {
                depth_cm: 40,
                moisture_percent: 23.5
            }]
        );
    }
}
