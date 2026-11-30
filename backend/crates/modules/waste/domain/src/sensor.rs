//! What the waste module measures: the distance from a level sensor to the
//! fill surface.

use domain::sensor_model::{AbilityKey, AbilityRange, AbilitySpec, SensorAbilityUnit};

pub const DISTANCE: &str = "distance";

pub fn distance() -> AbilityKey {
    AbilityKey::new(DISTANCE).expect("static ability key is valid")
}

pub fn abilities() -> Vec<AbilitySpec> {
    vec![AbilitySpec {
        key: distance(),
        unit: SensorAbilityUnit::Centimeter,
        // Ultrasonic level sensors on containers reach a few metres at most.
        range: Some(AbilityRange {
            min: 0.0,
            max: 1000.0,
        }),
        // Emptying a container drops the level at once.
        jump_limit_per_hour: None,
        counts_for_defect_streak: true,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};
    use domain::sensor::plausibility::{PlausibilityIssue, ReadingContext, evaluate};

    #[test]
    fn distance_beyond_a_thousand_centimeters_is_out_of_range() {
        let spec = &abilities()[0];
        let ctx = ReadingContext {
            previous: None,
            recorded_at: Utc::now(),
        };
        assert_eq!(evaluate(spec, 0.0, &ctx), None);
        assert_eq!(evaluate(spec, 1000.0, &ctx), None);
        assert!(matches!(
            evaluate(spec, 1000.1, &ctx),
            Some(PlausibilityIssue::OutOfRange { min, max }) if min == 0.0 && max == 1000.0
        ));
        assert!(evaluate(spec, -0.1, &ctx).is_some());
    }

    #[test]
    fn an_emptied_container_is_no_implausible_jump() {
        let spec = &abilities()[0];
        let now = Utc::now();
        let ctx = ReadingContext {
            previous: Some((5.0, now - Duration::minutes(5))),
            recorded_at: now,
        };
        assert_eq!(evaluate(spec, 120.0, &ctx), None);
    }
}
