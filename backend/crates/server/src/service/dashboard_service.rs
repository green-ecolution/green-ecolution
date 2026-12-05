use std::{collections::BTreeMap, sync::Arc};

use chrono::{DateTime, Utc};
use domain::{
    Id,
    authorization::{Action, Caller, Permission, ResourceKey, Visibility},
    module::{ModuleKey, Severity, rank_by},
    organization::Organization,
    sensor::{
        DataHealth, SensorSearchQuery, SensorSort, SensorSortField, SensorStatus, SensorView,
    },
    shared::{pagination::Pagination, sort::SortDirection},
    start_point::StartPointReader,
    target::TargetRef,
    vehicle::{VehicleReader, VehicleSearchQuery},
};
use module_kit::ports::{Authorizer, SensorPort, UserDirectory, resolve_target_org};

use super::{ServiceError, dashboard_registry::DashboardRegistry, org_chain};

pub const ATTENTION_LIMIT: usize = 6;

const SILENT_HOURS_AT_FULL_WEIGHT: f64 = 168.0;
const SUSPECT_WEIGHT: f64 = 0.5;

/// What the item points at: a module's object, or a core sensor (whose id is
/// the EUI string, not a UUID).
#[derive(Debug, Clone, PartialEq)]
pub enum AttentionSubject {
    Target(TargetRef),
    Sensor(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DashboardFigureRow {
    pub module: Option<ModuleKey>,
    pub kind: &'static str,
    pub count: i64,
    pub severity: Option<Severity>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DashboardAttentionRow {
    pub module: Option<ModuleKey>,
    pub subject: AttentionSubject,
    pub label: String,
    pub organization_id: Id<Organization>,
    pub severity: Severity,
    pub weight: f64,
    pub reason_code: &'static str,
    pub reason_values: BTreeMap<&'static str, i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DashboardTotalRow {
    pub module: Option<ModuleKey>,
    pub kind: &'static str,
    pub count: i64,
}

#[derive(Debug, Default)]
pub struct Dashboard {
    pub figures: Vec<DashboardFigureRow>,
    pub attention: Vec<DashboardAttentionRow>,
    pub totals: Vec<DashboardTotalRow>,
}

pub struct DashboardService {
    registry: Arc<DashboardRegistry>,
    sensors: Arc<dyn SensorPort>,
    vehicles: Arc<dyn VehicleReader>,
    start_points: Arc<dyn StartPointReader>,
    authorization: Arc<dyn Authorizer>,
    users: Arc<dyn UserDirectory>,
}

impl DashboardService {
    pub fn new(
        registry: Arc<DashboardRegistry>,
        sensors: Arc<dyn SensorPort>,
        vehicles: Arc<dyn VehicleReader>,
        start_points: Arc<dyn StartPointReader>,
        authorization: Arc<dyn Authorizer>,
        users: Arc<dyn UserDirectory>,
    ) -> Self {
        Self {
            registry,
            sensors,
            vehicles,
            start_points,
            authorization,
            users,
        }
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn get(&self, caller: Caller) -> Result<Dashboard, ServiceError> {
        self.get_at(caller, Utc::now()).await
    }

    async fn get_at(&self, caller: Caller, now: DateTime<Utc>) -> Result<Dashboard, ServiceError> {
        let mut dashboard = Dashboard::default();
        self.add_sensors(caller, now, &mut dashboard).await?;
        self.add_vehicles(caller, &mut dashboard).await?;
        self.add_stations(caller, &mut dashboard).await?;

        let modules = self.registry.collect(caller, ATTENTION_LIMIT).await;
        dashboard.figures.extend(
            modules
                .figures
                .into_iter()
                .map(|(key, f)| DashboardFigureRow {
                    module: Some(key),
                    kind: f.kind,
                    count: f.count,
                    severity: f.severity,
                }),
        );
        dashboard
            .attention
            .extend(
                modules
                    .attention
                    .into_iter()
                    .map(|(key, a)| DashboardAttentionRow {
                        module: Some(key),
                        subject: AttentionSubject::Target(a.target),
                        label: a.label,
                        organization_id: a.organization_id,
                        severity: a.severity,
                        weight: a.weight,
                        reason_code: a.reason_code,
                        reason_values: a.reason_values,
                    }),
            );
        dashboard.totals.extend(
            modules
                .totals
                .into_iter()
                .map(|(key, t)| DashboardTotalRow {
                    module: Some(key),
                    kind: t.kind,
                    count: t.count,
                }),
        );

        dashboard.attention = rank_by(dashboard.attention, ATTENTION_LIMIT, |r| {
            (r.severity, r.weight, r.label.as_str())
        });
        Ok(dashboard)
    }

    async fn visible(
        &self,
        caller: Caller,
        resource: ResourceKey,
    ) -> Result<Option<Visibility>, ServiceError> {
        let visible = self
            .authorization
            .visible_orgs_for(caller, Permission::new(resource, Action::Read))
            .await?;
        Ok(match visible {
            Visibility::Only(orgs) if orgs.is_empty() => None,
            visible => Some(visible),
        })
    }

    async fn add_sensors(
        &self,
        caller: Caller,
        now: DateTime<Utc>,
        out: &mut Dashboard,
    ) -> Result<(), ServiceError> {
        let Some(visible) = self.visible(caller, ResourceKey::SENSOR).await? else {
            return Ok(());
        };
        let pagination = Pagination::new(1, ATTENTION_LIMIT as u64);
        let offline = self
            .sensors
            .search_view(
                SensorSearchQuery {
                    visible: visible.clone(),
                    statuses: vec![SensorStatus::Offline],
                    sort: SensorSort {
                        field: SensorSortField::SilentFirst,
                        direction: SortDirection::Ascending,
                    },
                    ..SensorSearchQuery::default()
                },
                pagination,
            )
            .await?;
        let suspect = self
            .sensors
            .search_view(
                SensorSearchQuery {
                    visible,
                    data_health: vec![DataHealth::Suspect],
                    ..SensorSearchQuery::default()
                },
                pagination,
            )
            .await?;

        let offline_count = i64::try_from(offline.page.total).unwrap_or(i64::MAX);
        out.figures.push(DashboardFigureRow {
            module: None,
            kind: "sensor_offline",
            count: offline_count,
            severity: (offline_count > 0).then_some(Severity::Warning),
        });
        out.totals.push(DashboardTotalRow {
            module: None,
            kind: "sensor",
            count: i64::try_from(offline.total_unfiltered).unwrap_or(i64::MAX),
        });

        for view in &offline.page.items {
            out.attention.push(offline_row(view, now));
        }
        for view in suspect.page.items {
            let listed = out
                .attention
                .iter()
                .any(|r| r.subject == AttentionSubject::Sensor(view.id.clone()));
            if !listed {
                out.attention
                    .push(sensor_row(&view, SUSPECT_WEIGHT, "sensor_suspect", None));
            }
        }
        Ok(())
    }

    async fn add_vehicles(&self, caller: Caller, out: &mut Dashboard) -> Result<(), ServiceError> {
        let Some(visible) = self.visible(caller, ResourceKey::VEHICLE).await? else {
            return Ok(());
        };
        let page = self
            .vehicles
            .view_search(
                VehicleSearchQuery {
                    visible,
                    ..VehicleSearchQuery::default()
                },
                Pagination::new(1, 1),
            )
            .await?;
        out.totals.push(DashboardTotalRow {
            module: None,
            kind: "vehicle",
            count: i64::try_from(page.page.total).unwrap_or(i64::MAX),
        });
        Ok(())
    }

    async fn add_stations(&self, caller: Caller, out: &mut Dashboard) -> Result<(), ServiceError> {
        if self
            .visible(caller, ResourceKey::START_POINT)
            .await?
            .is_none()
        {
            return Ok(());
        }
        let org = match resolve_target_org(&*self.users, &*self.authorization, caller, None).await {
            Ok(org) => org,
            Err(ServiceError::MissingOrganization) => return Ok(()),
            Err(e) => return Err(e),
        };
        let hierarchy = self.authorization.hierarchy().await?;
        let chain = org_chain::related_orgs_nearest_first(&hierarchy, org);
        let stations = self
            .start_points
            .all(Visibility::Only(chain.into_iter().collect()))
            .await?;
        out.totals.push(DashboardTotalRow {
            module: None,
            kind: "station",
            count: i64::try_from(stations.len()).unwrap_or(i64::MAX),
        });
        Ok(())
    }
}

/// Silence of a week or more weighs 1.0; a sensor that never reported has no
/// hours to show, gets its own reason and weighs 1.0 as well.
fn offline_row(view: &SensorView, now: DateTime<Utc>) -> DashboardAttentionRow {
    match &view.latest_reading {
        Some(reading) => {
            let hours = (now - reading.created_at).num_hours().max(0);
            sensor_row(
                view,
                (hours as f64 / SILENT_HOURS_AT_FULL_WEIGHT).min(1.0),
                "sensor_offline",
                Some(("hours", hours)),
            )
        }
        None => sensor_row(view, 1.0, "sensor_never_reported", None),
    }
}

fn sensor_row(
    view: &SensorView,
    weight: f64,
    reason_code: &'static str,
    value: Option<(&'static str, i64)>,
) -> DashboardAttentionRow {
    DashboardAttentionRow {
        module: None,
        subject: AttentionSubject::Sensor(view.id.clone()),
        label: view.target_label.clone().unwrap_or_else(|| view.id.clone()),
        organization_id: Id::new(view.organization_id),
        severity: Severity::Warning,
        weight,
        reason_code,
        reason_values: value.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use async_trait::async_trait;
    use chrono::Duration;
    use domain::{
        RepositoryError,
        authorization::{AccessContext, OrgHierarchy},
        module::{AttentionItem, DashboardFigure, DashboardProvider, ObjectTotal},
        sensor::{SensorType, data::SensorReadingView},
        shared::pagination::{Page, SearchPage},
        start_point::{StartPoint, StartPointSnapshot},
        vehicle::{Vehicle, VehicleView},
    };
    use module_kit::{
        access::ModuleAccess,
        fakes::{AlwaysActive, FakeAuthorizer, FakeSensors, FakeUsers},
        ports::SensorPort,
    };
    use uuid::Uuid;

    use super::*;

    fn org(n: u128) -> Id<Organization> {
        Id::new(Uuid::from_u128(n))
    }

    fn sensor(
        id: &str,
        org_id: Id<Organization>,
        last_reading: Option<DateTime<Utc>>,
    ) -> SensorView {
        let at = last_reading.unwrap_or_else(Utc::now);
        SensorView {
            id: id.to_string(),
            created_at: at,
            updated_at: at,
            status: SensorStatus::Offline,
            sensor_type: SensorType::Lorawan,
            target: None,
            target_label: None,
            location: None,
            provider: None,
            additional_info: None,
            model: domain::sensor::view::SensorModelSummary {
                id: Uuid::now_v7(),
                name: "m".into(),
                abilities: vec![],
            },
            lorawan: None,
            latest_reading: last_reading.map(|created_at| SensorReadingView {
                id: Uuid::now_v7(),
                sensor_id: id.to_string(),
                created_at,
                updated_at: created_at,
                data: serde_json::Value::Null,
            }),
            organization_id: org_id.value(),
            data_health: DataHealth::Ok,
            implausible_recent: 0,
        }
    }

    /// Orders like the real query: `last_reading` puts sensors without a
    /// reading last, `silent_first` puts them first.
    struct OrderedSensors(Vec<SensorView>);

    #[async_trait]
    impl SensorPort for OrderedSensors {
        async fn view_by_id(
            &self,
            _: &domain::sensor::SensorId,
        ) -> Result<SensorView, ServiceError> {
            unimplemented!()
        }
        async fn view_by_ids(
            &self,
            _: &[domain::sensor::SensorId],
        ) -> Result<Vec<SensorView>, ServiceError> {
            unimplemented!()
        }
        async fn search_view(
            &self,
            query: SensorSearchQuery,
            pagination: Pagination,
        ) -> Result<SearchPage<SensorView>, ServiceError> {
            let mut views: Vec<SensorView> = self
                .0
                .iter()
                .filter(|v| query.statuses.is_empty() || query.statuses.contains(&v.status))
                .filter(|v| {
                    query.data_health.is_empty() || query.data_health.contains(&v.data_health)
                })
                .cloned()
                .collect();
            let reported = |v: &SensorView| v.latest_reading.as_ref().map(|r| r.created_at);
            match query.sort.field {
                SensorSortField::LastReading => {
                    views.sort_by_key(|v| (reported(v).is_none(), reported(v)))
                }
                SensorSortField::SilentFirst => {
                    views.sort_by_key(|v| (reported(v).is_some(), reported(v)))
                }
                _ => {}
            }
            let total = views.len() as u64;
            let items = views
                .into_iter()
                .take(pagination.limit() as usize)
                .collect();
            Ok(SearchPage {
                page: Page { items, total },
                total_unfiltered: total,
            })
        }
        async fn series(
            &self,
            _: &domain::sensor::SensorId,
            _: &domain::sensor_model::AbilityKey,
            _: DateTime<Utc>,
            _: DateTime<Utc>,
            _: domain::sensor::data::SeriesBucket,
        ) -> Result<Vec<domain::sensor::data::DepthSeries>, ServiceError> {
            unimplemented!()
        }
    }

    struct FixedVehicles(u64);

    #[async_trait]
    impl VehicleReader for FixedVehicles {
        async fn by_id(&self, _: Id<Vehicle>) -> Result<Vehicle, RepositoryError> {
            unimplemented!()
        }
        async fn by_ids(&self, _: &[Id<Vehicle>]) -> Result<Vec<Vehicle>, RepositoryError> {
            unimplemented!()
        }
        async fn by_plate(
            &self,
            _: &domain::vehicle::NumberPlate,
        ) -> Result<Option<Vehicle>, RepositoryError> {
            unimplemented!()
        }
        async fn view_by_id(&self, _: Id<Vehicle>) -> Result<VehicleView, RepositoryError> {
            unimplemented!()
        }
        async fn view_by_ids(
            &self,
            _: &[Id<Vehicle>],
        ) -> Result<Vec<VehicleView>, RepositoryError> {
            unimplemented!()
        }
        async fn view_search(
            &self,
            _: VehicleSearchQuery,
            _: Pagination,
        ) -> Result<SearchPage<VehicleView>, RepositoryError> {
            Ok(SearchPage {
                page: Page {
                    items: vec![],
                    total: self.0,
                },
                total_unfiltered: self.0,
            })
        }
        async fn view_by_type(
            &self,
            _: domain::vehicle::VehicleType,
            _: Pagination,
            _: Visibility,
        ) -> Result<Page<VehicleView>, RepositoryError> {
            unimplemented!()
        }
    }

    struct Stations(Vec<StartPoint>);

    #[async_trait]
    impl StartPointReader for Stations {
        async fn all(&self, visible: Visibility) -> Result<Vec<StartPoint>, RepositoryError> {
            Ok(self
                .0
                .iter()
                .filter(|p| match &visible {
                    Visibility::Unrestricted => true,
                    Visibility::Only(orgs) => orgs.contains(&p.organization_id()),
                })
                .cloned()
                .collect())
        }
        async fn by_id(&self, _: Id<StartPoint>) -> Result<StartPoint, RepositoryError> {
            unimplemented!()
        }
    }

    fn station(org_id: Id<Organization>) -> StartPoint {
        StartPoint::reconstitute(StartPointSnapshot {
            id: Uuid::now_v7(),
            name: "Depot".into(),
            latitude: 54.0,
            longitude: 9.0,
            replenishes: BTreeSet::new(),
            is_default: true,
            organization_id: org_id.value(),
        })
    }

    struct ModuleProvider;

    #[async_trait]
    impl DashboardProvider for ModuleProvider {
        fn resource(&self) -> ResourceKey {
            ResourceKey::SENSOR
        }
        async fn figures(&self, _: &Visibility) -> Result<Vec<DashboardFigure>, RepositoryError> {
            Ok(vec![])
        }
        async fn attention(
            &self,
            _: &Visibility,
            _: usize,
        ) -> Result<Vec<AttentionItem>, RepositoryError> {
            Ok(vec![AttentionItem {
                target: TargetRef::new("alpha", "thing", Uuid::now_v7()).unwrap(),
                label: "Modul".into(),
                organization_id: org(2),
                severity: Severity::Critical,
                weight: 0.1,
                reason_code: "thing_bad",
                reason_values: BTreeMap::new(),
            }])
        }
        async fn totals(&self, _: &Visibility) -> Result<Vec<ObjectTotal>, RepositoryError> {
            Ok(vec![])
        }
    }

    fn registry_with_module() -> Arc<DashboardRegistry> {
        let key = ModuleKey::new("alpha").unwrap();
        let access = ModuleAccess::new(
            key.clone(),
            Arc::new(FakeAuthorizer::with(AccessContext::unrestricted())),
            Arc::new(AlwaysActive::new(key.clone(), BTreeSet::from([org(2)]))),
        );
        let registry = DashboardRegistry::new();
        registry
            .install(
                [(
                    key,
                    (
                        Arc::new(ModuleProvider) as Arc<dyn DashboardProvider>,
                        access,
                    ),
                )]
                .into(),
            )
            .unwrap();
        Arc::new(registry)
    }

    fn service(
        registry: Arc<DashboardRegistry>,
        sensors: Vec<SensorView>,
        stations: Vec<StartPoint>,
    ) -> (DashboardService, Caller) {
        let hierarchy = OrgHierarchy::from_pairs([(org(1), None), (org(2), Some(org(1)))]);
        let ctx = AccessContext {
            hierarchy,
            ..AccessContext::unrestricted()
        };
        let user = Uuid::now_v7();
        let service = DashboardService::new(
            registry,
            Arc::new(FakeSensors::default().with_views(sensors)),
            Arc::new(FixedVehicles(2)),
            Arc::new(Stations(stations)),
            Arc::new(FakeAuthorizer::with(ctx)),
            Arc::new(FakeUsers::default().with(user, org(2))),
        );
        (service, Caller::unscoped(user))
    }

    #[tokio::test]
    async fn offline_sensor_weight_grows_with_silence() {
        let now = Utc::now();
        let (service, caller) = service(
            Arc::new(DashboardRegistry::new()),
            vec![
                sensor("a", org(2), Some(now - Duration::hours(24))),
                sensor("b", org(2), Some(now - Duration::hours(400))),
            ],
            vec![],
        );
        let dashboard = service.get_at(caller, now).await.unwrap();
        let weight = |label: &str| {
            dashboard
                .attention
                .iter()
                .find(|r| r.label == label)
                .unwrap()
                .weight
        };
        assert_eq!(weight("a"), 24.0 / 168.0);
        assert_eq!(weight("b"), 1.0);
        let a = dashboard.attention.iter().find(|r| r.label == "a").unwrap();
        assert_eq!(a.reason_code, "sensor_offline");
        assert_eq!(a.reason_values.get("hours"), Some(&24));
    }

    #[tokio::test]
    async fn core_rows_are_merged_and_ranked_with_module_rows() {
        let now = Utc::now();
        let (service, caller) = service(
            registry_with_module(),
            vec![sensor("s", org(2), Some(now - Duration::hours(100)))],
            vec![],
        );
        let dashboard = service.get_at(caller, now).await.unwrap();
        let labels: Vec<_> = dashboard
            .attention
            .iter()
            .map(|r| r.label.as_str())
            .collect();
        assert_eq!(labels, ["Modul", "s"]);
        assert_eq!(
            dashboard.attention[0].module,
            Some(ModuleKey::new("alpha").unwrap())
        );
        assert_eq!(dashboard.attention[1].module, None);
        let offline = dashboard
            .figures
            .iter()
            .find(|f| f.kind == "sensor_offline")
            .unwrap();
        assert_eq!(
            (offline.count, offline.severity),
            (1, Some(Severity::Warning))
        );
    }

    #[tokio::test]
    async fn stations_of_ancestors_count_for_the_checklist() {
        let (service, caller) = service(
            Arc::new(DashboardRegistry::new()),
            vec![],
            vec![station(org(1))],
        );
        let dashboard = service.get_at(caller, Utc::now()).await.unwrap();
        let total = |kind: &str| {
            dashboard
                .totals
                .iter()
                .find(|t| t.kind == kind)
                .map(|t| t.count)
        };
        assert_eq!(total("station"), Some(1));
        assert_eq!(total("vehicle"), Some(2));
        assert_eq!(total("sensor"), Some(0));
    }

    #[tokio::test]
    async fn a_sensor_that_never_reported_is_not_cut_by_the_limit() {
        let now = Utc::now();
        let mut sensors: Vec<SensorView> = (0..8)
            .map(|i| {
                sensor(
                    &format!("s{i}"),
                    org(2),
                    Some(now - Duration::hours(10 + i)),
                )
            })
            .collect();
        sensors.push(sensor("silent", org(2), None));
        let hierarchy = OrgHierarchy::from_pairs([(org(1), None), (org(2), Some(org(1)))]);
        let user = Uuid::now_v7();
        let service = DashboardService::new(
            Arc::new(DashboardRegistry::new()),
            Arc::new(OrderedSensors(sensors)),
            Arc::new(FixedVehicles(0)),
            Arc::new(Stations(vec![])),
            Arc::new(FakeAuthorizer::with(AccessContext {
                hierarchy,
                ..AccessContext::unrestricted()
            })),
            Arc::new(FakeUsers::default().with(user, org(2))),
        );
        let dashboard = service.get_at(Caller::unscoped(user), now).await.unwrap();
        let silent = dashboard
            .attention
            .iter()
            .find(|r| r.label == "silent")
            .expect("never-reported sensor stays in the list");
        assert_eq!(silent.weight, 1.0);
        assert_eq!(silent.reason_code, "sensor_never_reported");
        assert!(silent.reason_values.is_empty());
    }
}
