//! In-memory stand-ins for the ports, so a module's unit tests run without
//! the server and without a database.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Mutex,
};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::{
    Id, RepositoryError,
    authorization::{AccessContext, Caller, OrgHierarchy, Permission, Visibility},
    module::{ModuleActivationReader, ModuleKey, ModuleState},
    operation_plan::{OperationPlanSearchQuery, OperationPlanView},
    organization::Organization,
    planning::StopRef,
    plugin::Plugin,
    sensor::{
        SensorId, SensorSearchQuery, SensorView,
        data::{DepthSeries, SeriesBucket},
    },
    sensor_model::AbilityKey,
    shared::pagination::{Page, Pagination, SearchPage},
    target::TargetRef,
};
use uuid::Uuid;

use crate::{
    error::{AuthError, ServiceError},
    ports::{Authorizer, CommentPort, PlanPort, PluginKeyVerifier, SensorPort, UserDirectory},
};

pub struct FakeAuthorizer {
    ctx: AccessContext,
    enforced: bool,
}

impl FakeAuthorizer {
    /// Behaves like the demo bypass: everything is allowed, nothing enforced.
    pub fn unrestricted() -> Self {
        Self {
            ctx: AccessContext::unrestricted(),
            enforced: false,
        }
    }

    /// Every caller gets `ctx`, narrowed to the caller's scope.
    pub fn with(ctx: AccessContext) -> Self {
        Self {
            ctx,
            enforced: true,
        }
    }
}

#[async_trait]
impl Authorizer for FakeAuthorizer {
    async fn context_for(&self, caller: Caller) -> Result<AccessContext, ServiceError> {
        Ok(match caller.scope {
            Some(scope) => self.ctx.clone().with_scope(scope),
            None => self.ctx.clone(),
        })
    }

    async fn require(
        &self,
        caller: Caller,
        permission: Permission,
        org: Id<Organization>,
    ) -> Result<(), ServiceError> {
        if self.context_for(caller).await?.allows_in(permission, org) {
            Ok(())
        } else {
            Err(AuthError::Forbidden.into())
        }
    }

    async fn visible_orgs_for(
        &self,
        caller: Caller,
        permission: Permission,
    ) -> Result<Visibility, ServiceError> {
        Ok(self.context_for(caller).await?.visible_orgs(permission))
    }

    async fn hierarchy(&self) -> Result<OrgHierarchy, ServiceError> {
        Ok(self.ctx.hierarchy.clone())
    }

    fn enforced(&self) -> bool {
        self.enforced
    }
}

#[derive(Default)]
pub struct FakeUsers {
    organizations: HashMap<Uuid, Id<Organization>>,
}

impl FakeUsers {
    pub fn with(mut self, user_id: Uuid, organization: Id<Organization>) -> Self {
        self.organizations.insert(user_id, organization);
        self
    }
}

#[async_trait]
impl UserDirectory for FakeUsers {
    async fn organization_of(
        &self,
        user_id: Uuid,
    ) -> Result<Option<Id<Organization>>, ServiceError> {
        Ok(self.organizations.get(&user_id).copied())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SensorCall {
    ReleaseTarget(TargetRef),
    TransferWithTarget {
        sensor: SensorId,
        organization: Id<Organization>,
    },
}

#[derive(Default)]
pub struct FakeSensors {
    views: Vec<SensorView>,
    series: Vec<DepthSeries>,
    calls: Mutex<Vec<SensorCall>>,
}

impl FakeSensors {
    pub fn with_views(mut self, views: Vec<SensorView>) -> Self {
        self.views = views;
        self
    }

    /// Returned by every `series` call, whatever the sensor.
    pub fn with_series(mut self, series: Vec<DepthSeries>) -> Self {
        self.series = series;
        self
    }

    pub fn calls(&self) -> Vec<SensorCall> {
        self.calls.lock().unwrap().clone()
    }

    fn record(&self, call: SensorCall) {
        self.calls.lock().unwrap().push(call);
    }
}

#[async_trait]
impl SensorPort for FakeSensors {
    async fn view_by_id(&self, id: &SensorId) -> Result<SensorView, ServiceError> {
        self.views
            .iter()
            .find(|v| v.id == id.as_str())
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound.into())
    }

    async fn view_by_ids(&self, ids: &[SensorId]) -> Result<Vec<SensorView>, ServiceError> {
        Ok(self
            .views
            .iter()
            .filter(|v| ids.iter().any(|id| v.id == id.as_str()))
            .cloned()
            .collect())
    }

    async fn search_view(
        &self,
        _query: SensorSearchQuery,
        _pagination: Pagination,
    ) -> Result<SearchPage<SensorView>, ServiceError> {
        let total = self.views.len() as u64;
        Ok(SearchPage {
            page: Page {
                items: self.views.clone(),
                total,
            },
            total_unfiltered: total,
        })
    }

    async fn series(
        &self,
        _id: &SensorId,
        _ability: &AbilityKey,
        _from: DateTime<Utc>,
        _to: DateTime<Utc>,
        _bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, ServiceError> {
        Ok(self.series.clone())
    }

    async fn release_target(&self, target: &TargetRef) -> Result<(), ServiceError> {
        self.record(SensorCall::ReleaseTarget(target.clone()));
        Ok(())
    }

    async fn transfer_with_target(
        &self,
        id: &SensorId,
        target: Id<Organization>,
    ) -> Result<(), ServiceError> {
        self.record(SensorCall::TransferWithTarget {
            sensor: id.clone(),
            organization: target,
        });
        Ok(())
    }
}

#[derive(Default)]
pub struct FakePlans {
    plans: Vec<OperationPlanView>,
    calls: Mutex<Vec<(ModuleKey, StopRef)>>,
}

impl FakePlans {
    pub fn with_plans(mut self, plans: Vec<OperationPlanView>) -> Self {
        self.plans = plans;
        self
    }

    /// The `remove_stop` calls in order.
    pub fn calls(&self) -> Vec<(ModuleKey, StopRef)> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl PlanPort for FakePlans {
    async fn search_view(
        &self,
        _query: OperationPlanSearchQuery,
        _pagination: Pagination,
    ) -> Result<Page<OperationPlanView>, ServiceError> {
        Ok(Page {
            items: self.plans.clone(),
            total: self.plans.len() as u64,
        })
    }

    async fn remove_stop(&self, module: &ModuleKey, stop: StopRef) -> Result<u64, ServiceError> {
        self.calls.lock().unwrap().push((module.clone(), stop));
        Ok(0)
    }
}

#[derive(Default)]
pub struct FakeComments {
    calls: Mutex<Vec<TargetRef>>,
}

impl FakeComments {
    /// The targets passed to `delete_for_target`, in order.
    pub fn calls(&self) -> Vec<TargetRef> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl CommentPort for FakeComments {
    async fn delete_for_target(&self, target: &TargetRef) -> Result<u64, ServiceError> {
        self.calls.lock().unwrap().push(target.clone());
        Ok(0)
    }
}

pub struct FakePluginKeys {
    enabled: bool,
    keys: HashMap<String, Plugin>,
}

impl FakePluginKeys {
    pub fn new() -> Self {
        Self {
            enabled: true,
            keys: HashMap::new(),
        }
    }

    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..Self::new()
        }
    }

    pub fn with_key(mut self, raw_key: impl Into<String>, plugin: Plugin) -> Self {
        self.keys.insert(raw_key.into(), plugin);
        self
    }
}

impl Default for FakePluginKeys {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PluginKeyVerifier for FakePluginKeys {
    fn enabled(&self) -> bool {
        self.enabled
    }

    async fn authenticate(&self, raw_key: &str) -> Result<Plugin, ServiceError> {
        let plugin = self.keys.get(raw_key).ok_or(AuthError::PluginKeyInvalid)?;
        if !plugin.enabled() {
            return Err(AuthError::PluginDisabled.into());
        }
        Ok(plugin.clone())
    }
}

/// The module behind `key` is released and switched on in every organization;
/// `orgs` is what the list queries (`active_orgs`, `released_orgs`, `tenants`) report.
pub struct AlwaysActive {
    key: ModuleKey,
    orgs: BTreeSet<Id<Organization>>,
}

impl AlwaysActive {
    pub fn new(key: ModuleKey, orgs: impl IntoIterator<Item = Id<Organization>>) -> Self {
        Self {
            key,
            orgs: orgs.into_iter().collect(),
        }
    }

    fn states(&self) -> BTreeMap<ModuleKey, ModuleState> {
        BTreeMap::from([(
            self.key.clone(),
            ModuleState {
                released: true,
                enabled: true,
            },
        )])
    }
}

#[async_trait]
impl ModuleActivationReader for AlwaysActive {
    async fn resolve(
        &self,
        _org: Id<Organization>,
    ) -> Result<BTreeMap<ModuleKey, ModuleState>, RepositoryError> {
        Ok(self.states())
    }

    async fn active_orgs(
        &self,
        key: &ModuleKey,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        Ok(if *key == self.key {
            self.orgs.clone()
        } else {
            BTreeSet::new()
        })
    }

    async fn released_orgs(
        &self,
        key: &ModuleKey,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        self.active_orgs(key).await
    }

    async fn tenants(
        &self,
    ) -> Result<BTreeMap<Id<Organization>, BTreeMap<ModuleKey, ModuleState>>, RepositoryError> {
        Ok(self.orgs.iter().map(|org| (*org, self.states())).collect())
    }
}
