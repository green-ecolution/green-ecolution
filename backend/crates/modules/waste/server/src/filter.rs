use std::{collections::BTreeSet, sync::Arc};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::{Id, organization::Organization, shared::error::ValidationError};
use module_kit::{
    error::ServiceError,
    list::contributed::{ObjectFilter, ObjectSubquery},
};
use uuid::Uuid;
use waste_domain::fill::{FillFilter, FillState, OrganizationFillBounds};

use crate::service::fill_rules::{FillRules, FillRulesResolver};

pub const FILL_STATE: &str = "fill_state";
const PARAM: &str = "waste.fill_state";

pub fn filter_for(
    state: FillState,
    now: DateTime<Utc>,
    rules: &[(Id<Organization>, FillRules)],
) -> FillFilter {
    let bounds = rules
        .iter()
        .map(|(org, rules)| {
            let fresh = Some(now - rules.stale_after);
            let threshold = Some(rules.threshold.fraction());
            let (min_fraction, max_fraction, measured_after, stale_before) = match state {
                FillState::Full => (threshold, None, fresh, None),
                FillState::Normal => (None, threshold, fresh, None),
                FillState::Empty => (None, None, fresh, None),
                FillState::Unknown => (None, None, None, fresh),
            };
            OrganizationFillBounds {
                organization_id: *org,
                min_fraction,
                max_fraction,
                measured_after,
                stale_before,
            }
        })
        .collect();
    let (require_measurement, not_emptied_since_measurement, emptied_after_measurement) =
        match state {
            FillState::Full | FillState::Normal => (true, true, false),
            FillState::Empty => (true, false, true),
            FillState::Unknown => (false, false, false),
        };
    FillFilter {
        bounds,
        require_measurement,
        not_emptied_since_measurement,
        emptied_after_measurement,
    }
}

/// Each bin is judged by the rules of its own organization, so the filter
/// and the `fill_state` label of a listed bin always agree.
pub struct FillStateFilter {
    fill_rules: Arc<FillRulesResolver>,
}

impl FillStateFilter {
    pub fn new(fill_rules: Arc<FillRulesResolver>) -> Self {
        Self { fill_rules }
    }
}

fn parse(value: &str) -> Result<FillState, ServiceError> {
    value.parse().map_err(|_| {
        ValidationError::InvalidFormat {
            field: PARAM,
            reason: format!("{value:?} is none of empty, normal, full, unknown"),
        }
        .into()
    })
}

struct BoundsColumns {
    organization_ids: Vec<Uuid>,
    min_fractions: Vec<Option<f64>>,
    max_fractions: Vec<Option<f64>>,
    measured_after: Vec<Option<DateTime<Utc>>>,
    stale_before: Vec<Option<DateTime<Utc>>>,
}

impl From<&[OrganizationFillBounds]> for BoundsColumns {
    fn from(bounds: &[OrganizationFillBounds]) -> Self {
        Self {
            organization_ids: bounds.iter().map(|b| b.organization_id.value()).collect(),
            min_fractions: bounds.iter().map(|b| b.min_fraction).collect(),
            max_fractions: bounds.iter().map(|b| b.max_fraction).collect(),
            measured_after: bounds.iter().map(|b| b.measured_after).collect(),
            stale_before: bounds.iter().map(|b| b.stale_before).collect(),
        }
    }
}

#[async_trait]
impl ObjectFilter for FillStateFilter {
    fn name(&self) -> &'static str {
        FILL_STATE
    }

    async fn subquery(
        &self,
        values: &[String],
        orgs: &[Id<Organization>],
    ) -> Result<ObjectSubquery, ServiceError> {
        let wanted = values
            .iter()
            .map(|value| parse(value))
            .collect::<Result<BTreeSet<_>, _>>()?;
        let mut rules = Vec::with_capacity(orgs.len());
        for org in orgs {
            rules.push((*org, self.fill_rules.rules_for(*org).await?));
        }
        let now = Utc::now();
        let filters: Vec<(FillFilter, BoundsColumns)> = wanted
            .into_iter()
            .map(|state| {
                let filter = filter_for(state, now, &rules);
                let columns = BoundsColumns::from(filter.bounds.as_slice());
                (filter, columns)
            })
            .collect();
        Ok(ObjectSubquery::new(move |qb| {
            if filters.is_empty() {
                qb.push("SELECT b.id FROM bins b WHERE FALSE");
            }
            for (i, (filter, columns)) in filters.iter().enumerate() {
                if i > 0 {
                    qb.push(" UNION ");
                }
                qb.push(
                    "SELECT b.id FROM bins b \
                     LEFT JOIN waste_bin_states s ON s.bin_id = b.id \
                     JOIN unnest(",
                )
                .push_bind(columns.organization_ids.clone())
                .push("::uuid[], ")
                .push_bind(columns.min_fractions.clone())
                .push("::float8[], ")
                .push_bind(columns.max_fractions.clone())
                .push("::float8[], ")
                .push_bind(columns.measured_after.clone())
                .push("::timestamptz[], ")
                .push_bind(columns.stale_before.clone())
                .push(
                    "::timestamptz[]) \
                     AS f(organization_id, min_fraction, max_fraction, measured_after, stale_before) \
                     ON f.organization_id = b.organization_id \
                     WHERE (f.min_fraction IS NULL OR s.fill_fraction >= f.min_fraction) \
                       AND (f.max_fraction IS NULL OR s.fill_fraction < f.max_fraction) \
                       AND (f.measured_after IS NULL OR s.fill_measured_at >= f.measured_after) \
                       AND (f.stale_before IS NULL OR s.fill_measured_at IS NULL \
                            OR s.fill_measured_at < f.stale_before)",
                );
                if filter.require_measurement {
                    qb.push(" AND s.fill_measured_at IS NOT NULL");
                }
                if filter.not_emptied_since_measurement {
                    qb.push(
                        " AND (s.last_emptied_at IS NULL \
                         OR s.last_emptied_at <= s.fill_measured_at)",
                    );
                }
                if filter.emptied_after_measurement {
                    qb.push(" AND s.last_emptied_at > s.fill_measured_at");
                }
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};
    use waste_domain::settings::FullThreshold;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 2, 8, 0, 0).unwrap()
    }

    fn org() -> Id<Organization> {
        Id::new(uuid::Uuid::from_u128(1))
    }

    fn rules(percent: i64) -> FillRules {
        FillRules {
            threshold: FullThreshold::new(percent).unwrap(),
            stale_after: Duration::hours(6),
        }
    }

    fn filter(state: FillState) -> FillFilter {
        filter_for(state, now(), &[(org(), rules(80))])
    }

    fn bounds(
        min_fraction: Option<f64>,
        max_fraction: Option<f64>,
        measured_after: Option<DateTime<Utc>>,
        stale_before: Option<DateTime<Utc>>,
    ) -> Vec<OrganizationFillBounds> {
        vec![OrganizationFillBounds {
            organization_id: org(),
            min_fraction,
            max_fraction,
            measured_after,
            stale_before,
        }]
    }

    #[test]
    fn full_needs_a_fresh_reading_at_or_above_the_threshold_without_emptying() {
        assert_eq!(
            filter(FillState::Full),
            FillFilter {
                bounds: bounds(Some(0.8), None, Some(now() - Duration::hours(6)), None),
                require_measurement: true,
                not_emptied_since_measurement: true,
                emptied_after_measurement: false,
            }
        );
    }

    #[test]
    fn normal_needs_a_fresh_reading_below_the_threshold_without_emptying() {
        assert_eq!(
            filter(FillState::Normal),
            FillFilter {
                bounds: bounds(None, Some(0.8), Some(now() - Duration::hours(6)), None),
                require_measurement: true,
                not_emptied_since_measurement: true,
                emptied_after_measurement: false,
            }
        );
    }

    #[test]
    fn empty_needs_a_fresh_reading_followed_by_an_emptying() {
        assert_eq!(
            filter(FillState::Empty),
            FillFilter {
                bounds: bounds(None, None, Some(now() - Duration::hours(6)), None),
                require_measurement: true,
                emptied_after_measurement: true,
                ..Default::default()
            }
        );
    }

    #[test]
    fn unknown_matches_missing_or_stale_readings() {
        assert_eq!(
            filter(FillState::Unknown),
            FillFilter {
                bounds: bounds(None, None, None, Some(now() - Duration::hours(6))),
                ..Default::default()
            }
        );
    }

    #[test]
    fn every_organization_gets_its_own_threshold() {
        let other = Id::new(uuid::Uuid::from_u128(2));
        let filter = filter_for(
            FillState::Full,
            now(),
            &[(org(), rules(80)), (other, rules(90))],
        );
        let thresholds: Vec<(Id<Organization>, Option<f64>)> = filter
            .bounds
            .iter()
            .map(|b| (b.organization_id, b.min_fraction))
            .collect();
        assert_eq!(thresholds, [(org(), Some(0.8)), (other, Some(0.9))]);
    }

    #[test]
    fn a_bad_value_is_a_validation_error() {
        assert!(matches!(
            parse("overflowing"),
            Err(ServiceError::Validation(_))
        ));
        assert_eq!(parse("full").unwrap(), FillState::Full);
    }
}
