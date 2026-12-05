use std::{collections::BTreeMap, sync::Arc};

use async_trait::async_trait;
use domain::{
    RepositoryError,
    authorization::{ResourceKey, Visibility},
    module::dashboard::{AttentionItem, DashboardFigure, DashboardProvider, ObjectTotal, Severity},
    shared::pagination::Pagination,
};
use module_kit::error::ServiceError;
use sqlx::PgPool;
use waste_domain::fill::FillState;

use crate::{
    error::WasteError,
    resources,
    service::waste_bin_service::{WasteBinListQuery, WasteBinService, WasteBinState},
    targets::bin_target,
};

const BIN_FULL: &str = "bin_full";

pub struct WasteDashboard {
    bins: Arc<WasteBinService>,
    pool: PgPool,
}

impl WasteDashboard {
    pub fn new(bins: Arc<WasteBinService>, pool: PgPool) -> Self {
        Self { bins, pool }
    }

    /// Goes through the service so each organization's own full threshold applies.
    async fn full_bins(
        &self,
        visible: &Visibility,
        limit: u64,
    ) -> Result<(Vec<WasteBinState>, u64), RepositoryError> {
        let query = WasteBinListQuery {
            fill_state: Some(FillState::Full),
            fullest_first: true,
            ..Default::default()
        };
        let result = self
            .bins
            .list(query, Pagination::new(1, limit), visible)
            .await
            .map_err(repository_error)?;
        Ok((result.page.items, result.page.total))
    }
}

fn repository_error(e: WasteError) -> RepositoryError {
    match e {
        WasteError::Core(ServiceError::Repository(e)) => e,
        e => RepositoryError::Internal(e.to_string()),
    }
}

fn attention_from(state: WasteBinState) -> Option<AttentionItem> {
    let fill = state.view.fill?;
    Some(AttentionItem {
        target: bin_target(state.view.id),
        label: state.view.number.as_str().to_owned(),
        organization_id: state.view.organization_id,
        severity: Severity::Critical,
        weight: fill.fraction.clamp(0.0, 1.0),
        reason_code: BIN_FULL,
        reason_values: BTreeMap::from([("percent", (fill.fraction * 100.0).round() as i64)]),
    })
}

#[async_trait]
impl DashboardProvider for WasteDashboard {
    fn resource(&self) -> ResourceKey {
        resources::WASTE_BIN
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn figures(&self, visible: &Visibility) -> Result<Vec<DashboardFigure>, RepositoryError> {
        let (_, total) = self.full_bins(visible, 1).await?;
        Ok(vec![DashboardFigure {
            kind: BIN_FULL,
            count: i64::try_from(total).unwrap_or(i64::MAX),
            severity: Some(Severity::Critical),
        }])
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn attention(
        &self,
        visible: &Visibility,
        limit: usize,
    ) -> Result<Vec<AttentionItem>, RepositoryError> {
        let (items, _) = self
            .full_bins(visible, u64::try_from(limit).unwrap_or(u64::MAX))
            .await?;
        Ok(items.into_iter().filter_map(attention_from).collect())
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn totals(&self, visible: &Visibility) -> Result<Vec<ObjectTotal>, RepositoryError> {
        let visible_ids = visible.clone().into_raw_ids();
        let count = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "count!" FROM waste_bins
            WHERE $1::uuid[] IS NULL OR organization_id = ANY($1)"#,
            visible_ids.as_deref(),
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(vec![ObjectTotal { kind: "bin", count }])
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, sync::Arc};

    use chrono::{DateTime, Duration, Utc};
    use domain::{
        Id, RepositoryError,
        authorization::{OrgHierarchy, Visibility},
        module::dashboard::{DashboardProvider, Severity},
        organization::{Organization, OrganizationReader, OrganizationResourceCounts},
        settings::{
            EffectiveSettings, SettingsResolver,
            values::{DefectStreak, MapView, SensorOfflineAfter},
        },
        shared::{
            coordinates::Coordinate,
            pagination::{Page, Pagination, SearchPage},
        },
    };
    use module_kit::{
        fakes::{FakePlans, FakeTargets, FixedSettings},
        settings::SettingsDeclaration,
    };
    use uuid::Uuid;
    use waste_domain::{
        settings::FullThreshold,
        waste_bin::{
            WasteBin, WasteBinDraft, WasteBinReader, WasteBinSearchQuery, WasteBinSnapshot,
            WasteBinView, WasteBinWriter,
        },
    };

    use sqlx::PgPool;

    use super::*;
    use crate::{
        service::{fill_rules::FillRulesResolver, waste_bin_service::WasteBinService},
        settings::FULL_THRESHOLD,
    };

    /// Applies the fill bounds and the sort like the Postgres query does.
    struct Bins(Vec<WasteBinView>);

    #[async_trait::async_trait]
    impl WasteBinReader for Bins {
        async fn by_id(&self, _id: Id<WasteBin>) -> Result<WasteBin, RepositoryError> {
            unimplemented!()
        }
        async fn by_ids(&self, _ids: &[Id<WasteBin>]) -> Result<Vec<WasteBin>, RepositoryError> {
            unimplemented!()
        }
        async fn view_by_id(&self, _id: Id<WasteBin>) -> Result<WasteBinView, RepositoryError> {
            unimplemented!()
        }
        async fn view_by_ids(
            &self,
            _ids: &[Id<WasteBin>],
        ) -> Result<Vec<WasteBinView>, RepositoryError> {
            unimplemented!()
        }
        async fn view_search(
            &self,
            query: WasteBinSearchQuery,
            pagination: Pagination,
            _visibility: &Visibility,
        ) -> Result<SearchPage<WasteBinView>, RepositoryError> {
            let fill = query.fill.unwrap_or_default();
            let mut items: Vec<WasteBinView> = self
                .0
                .iter()
                .filter(|v| {
                    let Some(b) = fill
                        .bounds
                        .iter()
                        .find(|b| b.organization_id == v.organization_id)
                    else {
                        return fill.bounds.is_empty();
                    };
                    v.fill.is_some_and(|f| {
                        b.min_fraction.is_none_or(|min| f.fraction >= min)
                            && b.measured_after.is_none_or(|t| f.measured_at >= t)
                    })
                })
                .cloned()
                .collect();
            if query.fullest_first {
                items.sort_by(|a, b| {
                    let f = |v: &WasteBinView| v.fill.map_or(-1.0, |f| f.fraction);
                    f(b).total_cmp(&f(a))
                });
            }
            let total = items.len() as u64;
            items.truncate(pagination.limit() as usize);
            Ok(SearchPage {
                page: Page { items, total },
                total_unfiltered: total,
            })
        }
    }

    struct Unused;

    #[async_trait::async_trait]
    impl WasteBinWriter for Unused {
        async fn save_new(&self, _draft: WasteBinDraft) -> Result<WasteBin, RepositoryError> {
            unimplemented!()
        }
        async fn save(&self, _bin: &WasteBin) -> Result<(), RepositoryError> {
            unimplemented!()
        }
        async fn save_fill_level(&self, _bin: &WasteBin) -> Result<(), RepositoryError> {
            unimplemented!()
        }
        async fn save_emptied(&self, _bin: &WasteBin) -> Result<(), RepositoryError> {
            unimplemented!()
        }
        async fn delete(&self, _id: Id<WasteBin>) -> Result<(), RepositoryError> {
            unimplemented!()
        }
    }

    #[async_trait::async_trait]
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

    #[async_trait::async_trait]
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

    fn view(number: &str, org: Id<Organization>, fraction: Option<f64>) -> WasteBinView {
        let measured_at: Option<DateTime<Utc>> = fraction.map(|_| Utc::now() - Duration::hours(1));
        let bin = WasteBin::reconstitute(WasteBinSnapshot {
            id: Uuid::now_v7(),
            number: number.into(),
            latitude: 54.78,
            longitude: 9.43,
            volume_liters: 240.0,
            depth_cm: 100,
            organization_id: org.value(),
            provider: None,
            additional_informations: None,
            fill_fraction: fraction,
            fill_measured_at: measured_at,
            last_emptied_at: None,
        })
        .unwrap();
        WasteBinView {
            id: bin.id,
            number: bin.number.clone(),
            coordinate: bin.coordinate,
            volume: bin.volume,
            depth: bin.depth,
            organization_id: org,
            provenance: bin.provenance().clone(),
            fill: bin.fill(),
            last_emptied_at: None,
            sensor_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn provider(views: Vec<WasteBinView>) -> WasteDashboard {
        let bins = Arc::new(Bins(views));
        let service = WasteBinService::new(
            bins,
            Arc::new(Unused),
            Arc::new(FakePlans::default()),
            Arc::new(FakeTargets::default()),
            Arc::new(FillRulesResolver::new(
                Arc::new(Unused),
                Arc::new(FixedSettings::new(
                    SettingsDeclaration::new()
                        .field(FULL_THRESHOLD, FullThreshold::new(80).unwrap())
                        .unwrap(),
                )),
            )),
            Arc::new(Unused),
        );
        WasteDashboard::new(
            Arc::new(service),
            PgPool::connect_lazy("postgres://localhost/unused").unwrap(),
        )
    }

    #[tokio::test]
    async fn full_bins_become_critical_items() {
        let org = Id::new_v7();
        let full = view("AB-1", org, Some(0.96));
        let dashboard = provider(vec![full.clone(), view("AB-2", org, Some(0.5))]);

        let items = dashboard.attention(&only(org), 6).await.unwrap();

        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item.severity, Severity::Critical);
        assert!((item.weight - 0.96).abs() < 1e-9);
        assert_eq!(item.label, "AB-1");
        assert_eq!(item.reason_code, "bin_full");
        assert_eq!(item.reason_values["percent"], 96);
        assert_eq!(item.organization_id, org);
        assert_eq!(item.target, crate::targets::bin_target(full.id));
    }

    #[tokio::test]
    async fn the_fullest_bins_win_the_limit() {
        let org = Id::new_v7();
        let bins = (0..4)
            .map(|i| view(&format!("B-{i}"), org, Some(0.85 + f64::from(i) * 0.03)))
            .collect();
        let items = provider(bins).attention(&only(org), 2).await.unwrap();

        let labels: Vec<_> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, ["B-3", "B-2"]);
    }

    #[tokio::test]
    async fn the_figure_counts_all_full_bins_not_just_the_page() {
        let org = Id::new_v7();
        let bins = (0..8)
            .map(|i| view(&format!("B-{i}"), org, Some(0.9)))
            .chain([view("calm", org, Some(0.1)), view("silent", org, None)])
            .collect();
        let figures = provider(bins).figures(&only(org)).await.unwrap();

        assert_eq!(figures.len(), 1);
        assert_eq!(figures[0].kind, "bin_full");
        assert_eq!(figures[0].count, 8);
        assert_eq!(figures[0].severity, Some(Severity::Critical));
    }
}
