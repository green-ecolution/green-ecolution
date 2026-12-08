use std::{collections::BTreeMap, sync::Arc};

use async_trait::async_trait;
use bins_domain::bin::Bin;
use chrono::{DateTime, Utc};
use domain::{
    Id, RepositoryError,
    authorization::{ResourceKey, Visibility},
    module::dashboard::{AttentionItem, DashboardFigure, DashboardProvider, ObjectTotal, Severity},
    organization::{Organization, OrganizationReader},
};

use crate::service::fill_rules::FillRulesResolver;

const BIN_FULL: &str = "bin_full";

/// When one organization's bins count as full right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FullRule {
    pub organization_id: Id<Organization>,
    pub min_fraction: f64,
    pub measured_after: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FullBin {
    pub id: Id<Bin>,
    pub number: String,
    pub organization_id: Id<Organization>,
    pub fraction: f64,
}

/// Full bins, fullest first, and how many there are in total.
#[async_trait]
pub trait FullBins: Send + Sync {
    async fn fullest(
        &self,
        rules: &[FullRule],
        limit: i64,
    ) -> Result<(Vec<FullBin>, i64), RepositoryError>;
}

pub struct WasteDashboard {
    bins: Arc<dyn FullBins>,
    organizations: Arc<dyn OrganizationReader>,
    fill_rules: Arc<FillRulesResolver>,
}

impl WasteDashboard {
    pub fn new(
        bins: Arc<dyn FullBins>,
        organizations: Arc<dyn OrganizationReader>,
        fill_rules: Arc<FillRulesResolver>,
    ) -> Self {
        Self {
            bins,
            organizations,
            fill_rules,
        }
    }

    /// Each organization's own threshold and staleness limit apply, as on a bin's label.
    async fn full_bins(
        &self,
        visible: &Visibility,
        limit: i64,
    ) -> Result<(Vec<FullBin>, i64), RepositoryError> {
        let orgs: Vec<Id<Organization>> = match visible {
            Visibility::Only(orgs) => orgs.iter().copied().collect(),
            Visibility::Unrestricted => self
                .organizations
                .all()
                .await?
                .into_iter()
                .map(|o| o.id)
                .collect(),
        };
        let now = Utc::now();
        let mut rules = Vec::with_capacity(orgs.len());
        for org in orgs {
            let r = self.fill_rules.rules_for(org).await?;
            rules.push(FullRule {
                organization_id: org,
                min_fraction: r.threshold.fraction(),
                measured_after: now - r.stale_after,
            });
        }
        self.bins.fullest(&rules, limit).await
    }
}

fn attention_from(bin: FullBin) -> AttentionItem {
    AttentionItem {
        target: bins_domain::bin_target(bin.id),
        label: bin.number,
        organization_id: bin.organization_id,
        severity: Severity::Critical,
        weight: bin.fraction.clamp(0.0, 1.0),
        reason_code: BIN_FULL,
        reason_values: BTreeMap::from([("percent", (bin.fraction * 100.0).round() as i64)]),
    }
}

#[async_trait]
impl DashboardProvider for WasteDashboard {
    fn resource(&self) -> ResourceKey {
        bins_domain::WASTE_BIN
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn figures(&self, visible: &Visibility) -> Result<Vec<DashboardFigure>, RepositoryError> {
        let (_, total) = self.full_bins(visible, 0).await?;
        Ok(vec![DashboardFigure {
            kind: BIN_FULL,
            count: total,
            severity: Some(Severity::Critical),
        }])
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn attention(
        &self,
        visible: &Visibility,
        limit: usize,
    ) -> Result<Vec<AttentionItem>, RepositoryError> {
        let (bins, _) = self
            .full_bins(visible, i64::try_from(limit).unwrap_or(i64::MAX))
            .await?;
        Ok(bins.into_iter().map(attention_from).collect())
    }

    /// The bin total belongs to the bins inventory.
    async fn totals(&self, _visible: &Visibility) -> Result<Vec<ObjectTotal>, RepositoryError> {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use chrono::Duration;
    use domain::{
        authorization::OrgHierarchy,
        organization::OrganizationResourceCounts,
        settings::{
            EffectiveSettings, SettingsResolver,
            values::{DefectStreak, MapView, SensorOfflineAfter},
        },
        shared::coordinates::Coordinate,
    };
    use module_kit::{fakes::FixedSettings, settings::SettingsDeclaration};
    use waste_domain::settings::FullThreshold;

    use super::*;
    use crate::settings::FULL_THRESHOLD;

    struct Measured {
        bin: FullBin,
        measured_at: DateTime<Utc>,
    }

    /// Applies the rules and the order like the Postgres query does.
    struct Store(Vec<Measured>);

    #[async_trait]
    impl FullBins for Store {
        async fn fullest(
            &self,
            rules: &[FullRule],
            limit: i64,
        ) -> Result<(Vec<FullBin>, i64), RepositoryError> {
            let mut full: Vec<FullBin> = self
                .0
                .iter()
                .filter(|m| {
                    rules.iter().any(|r| {
                        r.organization_id == m.bin.organization_id
                            && m.bin.fraction >= r.min_fraction
                            && m.measured_at >= r.measured_after
                    })
                })
                .map(|m| m.bin.clone())
                .collect();
            full.sort_by(|a, b| b.fraction.total_cmp(&a.fraction));
            let total = full.len() as i64;
            full.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
            Ok((full, total))
        }
    }

    struct Unused;

    #[async_trait]
    impl OrganizationReader for Unused {
        async fn all(&self) -> Result<Vec<Organization>, RepositoryError> {
            Ok(Vec::new())
        }
        async fn by_id(&self, _id: Id<Organization>) -> Result<Organization, RepositoryError> {
            Err(RepositoryError::NotFound)
        }
        async fn hierarchy(&self) -> Result<OrgHierarchy, RepositoryError> {
            Ok(OrgHierarchy::from_pairs(Vec::new()))
        }
        async fn member_counts(&self) -> Result<HashMap<Id<Organization>, i64>, RepositoryError> {
            Ok(HashMap::new())
        }
        async fn resource_counts(
            &self,
        ) -> Result<HashMap<Id<Organization>, OrganizationResourceCounts>, RepositoryError>
        {
            Ok(HashMap::new())
        }
    }

    #[async_trait]
    impl SettingsResolver for Unused {
        async fn effective_for(
            &self,
            _org: Id<Organization>,
        ) -> Result<EffectiveSettings, RepositoryError> {
            Ok(EffectiveSettings {
                sensor_offline_after: SensorOfflineAfter::new(6 * 3_600).unwrap(),
                defect_streak: DefectStreak::new(3).unwrap(),
                map_view: MapView::new(Coordinate::new(54.78, 9.43).unwrap(), None).unwrap(),
            })
        }
    }

    fn only(org: Id<Organization>) -> Visibility {
        Visibility::Only([org].into())
    }

    fn bin(number: &str, org: Id<Organization>, fraction: f64) -> Measured {
        Measured {
            bin: FullBin {
                id: Id::new_v7(),
                number: number.into(),
                organization_id: org,
                fraction,
            },
            measured_at: Utc::now() - Duration::hours(1),
        }
    }

    fn provider(bins: Vec<Measured>) -> WasteDashboard {
        WasteDashboard::new(
            Arc::new(Store(bins)),
            Arc::new(Unused),
            Arc::new(FillRulesResolver::new(
                Arc::new(Unused),
                Arc::new(FixedSettings::new(
                    SettingsDeclaration::new()
                        .field(FULL_THRESHOLD, FullThreshold::new(80).unwrap())
                        .unwrap(),
                )),
            )),
        )
    }

    #[tokio::test]
    async fn full_bins_become_critical_items() {
        let org = Id::new_v7();
        let full = bin("AB-1", org, 0.96);
        let id = full.bin.id;
        let dashboard = provider(vec![full, bin("AB-2", org, 0.5)]);

        let items = dashboard.attention(&only(org), 6).await.unwrap();

        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item.severity, Severity::Critical);
        assert!((item.weight - 0.96).abs() < 1e-9);
        assert_eq!(item.label, "AB-1");
        assert_eq!(item.reason_code, "bin_full");
        assert_eq!(item.reason_values["percent"], 96);
        assert_eq!(item.organization_id, org);
        assert_eq!(item.target, bins_domain::bin_target(id));
    }

    #[tokio::test]
    async fn the_fullest_bins_win_the_limit() {
        let org = Id::new_v7();
        let bins = (0..4)
            .map(|i| bin(&format!("B-{i}"), org, 0.85 + f64::from(i) * 0.03))
            .collect();
        let items = provider(bins).attention(&only(org), 2).await.unwrap();

        let labels: Vec<_> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, ["B-3", "B-2"]);
    }

    #[tokio::test]
    async fn the_figure_counts_all_full_bins_not_just_the_page() {
        let org = Id::new_v7();
        let bins = (0..8)
            .map(|i| bin(&format!("B-{i}"), org, 0.9))
            .chain([bin("calm", org, 0.1)])
            .collect();
        let figures = provider(bins).figures(&only(org)).await.unwrap();

        assert_eq!(figures.len(), 1);
        assert_eq!(figures[0].kind, "bin_full");
        assert_eq!(figures[0].count, 8);
        assert_eq!(figures[0].severity, Some(Severity::Critical));
    }

    #[tokio::test]
    async fn bins_of_organizations_outside_the_visibility_are_not_counted() {
        let (org, other) = (Id::new_v7(), Id::new_v7());
        let figures = provider(vec![bin("mine", org, 0.9), bin("theirs", other, 0.9)])
            .figures(&only(org))
            .await
            .unwrap();
        assert_eq!(figures[0].count, 1);
    }
}
