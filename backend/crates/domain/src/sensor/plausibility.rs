//! Plausibility rules for incoming sensor readings.
//!
//! Rules are checked in order and the first violation wins. The bounds come
//! from the ability's declaration; an ability nobody declares, or a declared
//! one without a rule, is deliberately treated as plausible: a newly added
//! ability must not be rejected before its bounds are known.

use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};

use crate::sensor_model::{AbilityKey, AbilitySpec};

/// Stable discriminator persisted alongside a rejected value and localized by
/// the frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlausibilityReason {
    OutOfRange,
    ImplausibleJump,
}

impl PlausibilityReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OutOfRange => "out_of_range",
            Self::ImplausibleJump => "implausible_jump",
        }
    }
}

impl fmt::Display for PlausibilityReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
#[error("unknown plausibility reason: {0}")]
pub struct UnknownPlausibilityReason(pub String);

impl FromStr for PlausibilityReason {
    type Err = UnknownPlausibilityReason;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "out_of_range" => Ok(Self::OutOfRange),
            "implausible_jump" => Ok(Self::ImplausibleJump),
            other => Err(UnknownPlausibilityReason(other.to_owned())),
        }
    }
}

/// A violated rule, carrying the numbers that produced the verdict so a log
/// line or an API response can explain it without recomputing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlausibilityIssue {
    OutOfRange {
        min: f64,
        max: f64,
    },
    ImplausibleJump {
        previous: f64,
        per_hour: f64,
        limit: f64,
    },
}

impl PlausibilityIssue {
    pub fn reason(self) -> PlausibilityReason {
        match self {
            Self::OutOfRange { .. } => PlausibilityReason::OutOfRange,
            Self::ImplausibleJump { .. } => PlausibilityReason::ImplausibleJump,
        }
    }
}

/// What the jump rule needs beyond the value itself.
#[derive(Debug, Clone, Copy)]
pub struct ReadingContext {
    /// Last plausible value of the same ability at the same depth.
    pub previous: Option<(f64, DateTime<Utc>)>,
    pub recorded_at: DateTime<Utc>,
}

/// First violated rule, or `None` when the value is plausible.
pub fn evaluate(spec: &AbilitySpec, value: f64, ctx: &ReadingContext) -> Option<PlausibilityIssue> {
    if let Some(range) = spec.range
        && (value < range.min || value > range.max)
    {
        return Some(PlausibilityIssue::OutOfRange {
            min: range.min,
            max: range.max,
        });
    }

    let (previous, previous_at) = ctx.previous?;
    let limit = spec.jump_limit_per_hour?;
    let hours = (ctx.recorded_at - previous_at).num_milliseconds() as f64 / 3_600_000.0;
    if hours <= 0.0 {
        return None;
    }
    let per_hour = (value - previous).abs() / hours;
    (per_hour > limit).then_some(PlausibilityIssue::ImplausibleJump {
        previous,
        per_hour,
        limit,
    })
}

/// One flagged measurement, for the data-quality read model.
#[derive(Debug, Clone)]
pub struct ReadingQualityIssue {
    pub recorded_at: DateTime<Utc>,
    pub ability: AbilityKey,
    pub depth_cm: i32,
    pub value: f64,
    pub reason: PlausibilityReason,
}

/// Whether a sensor's recent uplinks suggest a hardware fault. Derived like
/// connectivity, never stored: a device cannot assert its own health.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataHealth {
    Ok,
    Suspect,
}

/// `recent_unusable` is newest-first, one entry per uplink that carried a
/// measurement ability. `true` means no measurement in that uplink was
/// plausible.
pub fn derive_data_health(recent_unusable: &[bool], streak_threshold: usize) -> DataHealth {
    if streak_threshold == 0 || recent_unusable.len() < streak_threshold {
        return DataHealth::Ok;
    }
    if recent_unusable[..streak_threshold].iter().all(|&u| u) {
        DataHealth::Suspect
    } else {
        DataHealth::Ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensor_model::{AbilityRange, SensorAbilityUnit};
    use chrono::{Duration, TimeZone, Utc};

    fn now() -> chrono::DateTime<chrono::Utc> {
        Utc.with_ymd_and_hms(2026, 6, 3, 12, 0, 0).unwrap()
    }

    fn ctx_without_previous() -> ReadingContext {
        ReadingContext {
            previous: None,
            recorded_at: now(),
        }
    }

    fn ctx_with_previous(value: f64, ago: Duration) -> ReadingContext {
        ReadingContext {
            previous: Some((value, now() - ago)),
            recorded_at: now(),
        }
    }

    fn spec(range: Option<(f64, f64)>, jump: Option<f64>) -> AbilitySpec {
        AbilitySpec {
            key: AbilityKey::new("level").unwrap(),
            unit: SensorAbilityUnit::Percent,
            range: range.map(|(min, max)| AbilityRange { min, max }),
            jump_limit_per_hour: jump,
            counts_for_defect_streak: true,
        }
    }

    fn bounded() -> AbilitySpec {
        spec(Some((0.0, 70.0)), Some(40.0))
    }

    #[test]
    fn values_on_both_bounds_are_plausible() {
        assert_eq!(evaluate(&bounded(), 0.0, &ctx_without_previous()), None);
        assert_eq!(evaluate(&bounded(), 70.0, &ctx_without_previous()), None);
    }

    #[test]
    fn a_value_outside_the_range_is_flagged_with_its_bounds() {
        let issue = evaluate(&bounded(), 70.1, &ctx_without_previous()).expect("flagged");
        assert_eq!(issue.reason(), PlausibilityReason::OutOfRange);
        assert!(matches!(
            issue,
            PlausibilityIssue::OutOfRange { min, max } if min == 0.0 && max == 70.0
        ));
        assert!(evaluate(&bounded(), -0.1, &ctx_without_previous()).is_some());
    }

    #[test]
    fn a_spec_without_a_range_accepts_any_value() {
        assert_eq!(
            evaluate(&spec(None, None), 9_999.0, &ctx_without_previous()),
            None
        );
    }

    #[test]
    fn missing_previous_value_skips_the_jump_rule() {
        assert_eq!(evaluate(&bounded(), 65.0, &ctx_without_previous()), None);
    }

    #[test]
    fn a_rise_within_the_limit_stays_plausible() {
        let ctx = ctx_with_previous(25.0, Duration::hours(1));
        assert_eq!(evaluate(&bounded(), 45.0, &ctx), None);
    }

    #[test]
    fn a_jump_beyond_the_limit_is_flagged() {
        let ctx = ctx_with_previous(10.0, Duration::hours(1));
        let issue = evaluate(&bounded(), 65.0, &ctx).expect("55/h must be flagged");
        assert_eq!(issue.reason(), PlausibilityReason::ImplausibleJump);
        assert!(matches!(
            issue,
            PlausibilityIssue::ImplausibleJump { previous, limit, .. }
                if previous == 10.0 && limit == 40.0
        ));
    }

    #[test]
    fn jump_rate_is_normalized_per_hour() {
        let ctx = ctx_with_previous(10.0, Duration::hours(3));
        assert_eq!(evaluate(&bounded(), 70.0, &ctx), None);
    }

    #[test]
    fn zero_elapsed_time_skips_the_jump_rule() {
        let ctx = ctx_with_previous(10.0, Duration::zero());
        assert_eq!(evaluate(&bounded(), 65.0, &ctx), None);
    }

    #[test]
    fn negative_elapsed_time_skips_the_jump_rule() {
        let ctx = ctx_with_previous(10.0, Duration::hours(-2));
        assert_eq!(evaluate(&bounded(), 65.0, &ctx), None);
    }

    #[test]
    fn a_spec_without_a_jump_limit_accepts_any_change() {
        let ctx = ctx_with_previous(2.9, Duration::minutes(10));
        assert_eq!(evaluate(&spec(Some((0.0, 20.0)), None), 13.7, &ctx), None);
    }

    #[test]
    fn range_is_checked_before_jump() {
        let ctx = ctx_with_previous(10.0, Duration::hours(1));
        let issue = evaluate(&bounded(), 6553.5, &ctx).expect("flagged");
        assert_eq!(issue.reason(), PlausibilityReason::OutOfRange);
    }

    #[test]
    fn core_device_abilities_keep_their_bounds() {
        let catalog = crate::sensor_model::AbilityCatalog::core();
        let rules = |k: &str| catalog.spec(&AbilityKey::new(k).unwrap()).unwrap().clone();
        let ctx = ctx_without_previous();
        assert_eq!(evaluate(&rules("temperature"), -40.0, &ctx), None);
        assert!(evaluate(&rules("temperature"), -41.0, &ctx).is_some());
        assert!(evaluate(&rules("humidity"), 100.1, &ctx).is_some());
        assert!(evaluate(&rules("battery"), 20.1, &ctx).is_some());
        let swap = ctx_with_previous(2.9, Duration::minutes(10));
        assert_eq!(evaluate(&rules("battery"), 3.7, &swap), None);
    }

    #[test]
    fn reason_round_trips_through_display_and_from_str() {
        for reason in [
            PlausibilityReason::OutOfRange,
            PlausibilityReason::ImplausibleJump,
        ] {
            let text = reason.to_string();
            assert_eq!(text.parse::<PlausibilityReason>().unwrap(), reason);
        }
        assert_eq!(PlausibilityReason::OutOfRange.to_string(), "out_of_range");
        assert_eq!(
            PlausibilityReason::ImplausibleJump.to_string(),
            "implausible_jump"
        );
    }

    #[test]
    fn unknown_reason_string_is_rejected() {
        assert!("above_soil_capacity".parse::<PlausibilityReason>().is_err());
    }

    #[test]
    fn health_is_ok_below_the_threshold() {
        assert_eq!(derive_data_health(&[true, true], 3), DataHealth::Ok);
    }

    #[test]
    fn health_is_suspect_exactly_at_the_threshold() {
        assert_eq!(
            derive_data_health(&[true, true, true], 3),
            DataHealth::Suspect
        );
    }

    #[test]
    fn a_usable_uplink_interrupts_the_streak() {
        assert_eq!(
            derive_data_health(&[false, true, true, true], 3),
            DataHealth::Ok
        );
    }

    #[test]
    fn only_the_newest_entries_count() {
        assert_eq!(
            derive_data_health(&[true, true, true, false], 3),
            DataHealth::Suspect
        );
    }

    #[test]
    fn empty_history_is_ok() {
        assert_eq!(derive_data_health(&[], 3), DataHealth::Ok);
    }

    #[test]
    fn zero_threshold_never_reports_suspect() {
        assert_eq!(derive_data_health(&[true, true, true], 0), DataHealth::Ok);
    }
}
