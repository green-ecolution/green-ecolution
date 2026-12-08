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
    ports::{Authorizer, PlanPort, PluginKeyVerifier, SensorPort, TargetLifecycle, UserDirectory},
};

pub struct FakeAuthorizer {
    ctx: AccessContext,
    enforced: bool,
}

impl FakeAuthorizer {
    /// Behaves like the demo bypass: everything is allowed, nothing enforced. It carries
    /// no organization tree, so unlike the real bypass it accepts any scope.
    pub fn unrestricted() -> Self {
        Self {
            ctx: AccessContext::unrestricted(),
            enforced: false,
        }
    }

    /// Every caller gets `ctx`, narrowed to the caller's scope; a scope outside
    /// the context's reachable organizations is refused like the real service does.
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
        match caller.scope {
            Some(scope) if self.enforced && !self.ctx.admits_scope(scope) => {
                Err(ServiceError::InvalidOrganizationScope)
            }
            Some(scope) => Ok(self.ctx.clone().with_scope(scope)),
            None => Ok(self.ctx.clone()),
        }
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

fn paginate<T>(items: Vec<T>, pagination: Pagination) -> Page<T> {
    let total = items.len() as u64;
    let items = items
        .into_iter()
        .skip(pagination.offset() as usize)
        .take(pagination.limit() as usize)
        .collect();
    Page { items, total }
}

fn visible_to(visible: &Visibility, organization: Uuid) -> bool {
    match visible {
        Visibility::Unrestricted => true,
        Visibility::Only(orgs) => orgs.contains(&Id::new(organization)),
    }
}

#[derive(Default)]
pub struct FakeSensors {
    views: Vec<SensorView>,
    series: Vec<DepthSeries>,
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

    /// Applies scope, filters and pagination but not `sort`: the order is the stored one.
    async fn search_view(
        &self,
        query: SensorSearchQuery,
        pagination: Pagination,
    ) -> Result<SearchPage<SensorView>, ServiceError> {
        let in_scope: Vec<SensorView> = self
            .views
            .iter()
            .filter(|v| visible_to(&query.visible, v.organization_id))
            .filter(|v| query.provider.is_none() || v.provider == query.provider)
            .cloned()
            .collect();
        let total_unfiltered = in_scope.len() as u64;
        let q = query
            .q
            .as_deref()
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(str::to_lowercase);
        let matching = in_scope
            .into_iter()
            .filter(|v| query.statuses.is_empty() || query.statuses.contains(&v.status))
            .filter(|v| {
                query.model_ids.is_empty()
                    || query.model_ids.iter().any(|id| id.value() == v.model.id)
            })
            .filter(|v| query.data_health.is_empty() || query.data_health.contains(&v.data_health))
            .filter(|v| query.attached.is_none_or(|a| a == v.target.is_some()))
            .filter(|v| {
                query
                    .target_module
                    .as_ref()
                    .is_none_or(|m| v.target.as_ref().is_some_and(|t| t.module == *m))
            })
            .filter(|v| query.ids.is_empty() || query.ids.iter().any(|id| v.id == id.as_str()))
            .filter(|v| {
                q.as_ref().is_none_or(|q| {
                    v.id.to_lowercase().contains(q) || v.model.name.to_lowercase().contains(q)
                })
            })
            .collect();
        Ok(SearchPage {
            page: paginate(matching, pagination),
            total_unfiltered,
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
}

#[derive(Default)]
pub struct FakePlans {
    plans: Mutex<Vec<OperationPlanView>>,
    calls: Mutex<Vec<(ModuleKey, StopRef)>>,
}

impl FakePlans {
    pub fn with_plans(mut self, plans: Vec<OperationPlanView>) -> Self {
        self.plans = Mutex::new(plans);
        self
    }

    /// The `remove_stop` calls in order.
    pub fn calls(&self) -> Vec<(ModuleKey, StopRef)> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl PlanPort for FakePlans {
    /// Applies module, scope, filters and pagination but not `sort`: the order is the stored one.
    async fn search_view(
        &self,
        query: OperationPlanSearchQuery,
        pagination: Pagination,
    ) -> Result<Page<OperationPlanView>, ServiceError> {
        let matching = self
            .plans
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.module == query.module)
            .filter(|p| visible_to(&query.visible, p.organization_id))
            .filter(|p| {
                query
                    .provider
                    .as_ref()
                    .is_none_or(|provider| p.provider.as_deref() == Some(provider.as_str()))
            })
            .filter(|p| query.statuses.is_empty() || query.statuses.contains(&p.status))
            .filter(|p| query.assigned_user.is_none_or(|u| p.user_ids.contains(&u)))
            .filter(|p| {
                query
                    .date_from
                    .is_none_or(|from| p.date.date_naive() >= from)
            })
            .filter(|p| query.date_to.is_none_or(|to| p.date.date_naive() < to))
            .cloned()
            .collect();
        Ok(paginate(matching, pagination))
    }

    /// Drops the stop from the stored plans of `module` and returns the entries removed.
    async fn remove_stop(&self, module: &ModuleKey, stop: StopRef) -> Result<u64, ServiceError> {
        self.calls.lock().unwrap().push((module.clone(), stop));
        let mut removed = 0;
        for plan in self.plans.lock().unwrap().iter_mut() {
            if plan.module != *module {
                continue;
            }
            let before = plan.stops.len();
            plan.stops.retain(|id| *id != stop.value());
            removed += (before - plan.stops.len()) as u64;
        }
        Ok(removed)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TargetCall {
    Deleted(TargetRef),
    Transferred(TargetRef, Id<Organization>),
}

#[derive(Default)]
pub struct FakeTargets {
    calls: Mutex<Vec<TargetCall>>,
    fail: bool,
}

impl FakeTargets {
    /// Records every call, then answers it with an internal error.
    pub fn failing() -> Self {
        Self {
            fail: true,
            ..Self::default()
        }
    }

    fn answer(&self) -> Result<(), ServiceError> {
        if self.fail {
            Err(RepositoryError::Internal("core cleanup failed".into()).into())
        } else {
            Ok(())
        }
    }

    /// The lifecycle calls in order.
    pub fn calls(&self) -> Vec<TargetCall> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl TargetLifecycle for FakeTargets {
    async fn deleted(&self, target: &TargetRef) -> Result<(), ServiceError> {
        self.calls
            .lock()
            .unwrap()
            .push(TargetCall::Deleted(target.clone()));
        self.answer()
    }

    async fn transferred(
        &self,
        target: &TargetRef,
        org: Id<Organization>,
    ) -> Result<(), ServiceError> {
        self.calls
            .lock()
            .unwrap()
            .push(TargetCall::Transferred(target.clone(), org));
        self.answer()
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
}

/// Released and switched on per organization, unlike [`AlwaysActive`], so a test
/// can tell an organization with the module off from one without it.
pub struct ActiveOnly {
    key: ModuleKey,
    released: BTreeSet<Id<Organization>>,
    enabled: BTreeSet<Id<Organization>>,
}

impl ActiveOnly {
    pub fn new(
        key: ModuleKey,
        released: impl IntoIterator<Item = Id<Organization>>,
        active: impl IntoIterator<Item = Id<Organization>>,
    ) -> Self {
        Self {
            key,
            released: released.into_iter().collect(),
            enabled: active.into_iter().collect(),
        }
    }

    fn state(&self, org: Id<Organization>) -> ModuleState {
        ModuleState {
            released: self.released.contains(&org),
            enabled: self.enabled.contains(&org),
        }
    }

    fn orgs_of(
        &self,
        key: &ModuleKey,
        pick: impl Fn(ModuleState) -> bool,
    ) -> BTreeSet<Id<Organization>> {
        if *key != self.key {
            return BTreeSet::new();
        }
        self.released
            .union(&self.enabled)
            .copied()
            .filter(|org| pick(self.state(*org)))
            .collect()
    }
}

#[async_trait]
impl ModuleActivationReader for ActiveOnly {
    async fn resolve(
        &self,
        org: Id<Organization>,
    ) -> Result<BTreeMap<ModuleKey, ModuleState>, RepositoryError> {
        Ok(BTreeMap::from([(self.key.clone(), self.state(org))]))
    }

    async fn active_orgs(
        &self,
        key: &ModuleKey,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        Ok(self.orgs_of(key, ModuleState::active))
    }

    async fn released_orgs(
        &self,
        key: &ModuleKey,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        Ok(self.orgs_of(key, |state| state.released))
    }
}

/// Several modules, each released and switched on in the organizations given
/// to `active_in` and off everywhere else; a module never named is absent.
#[derive(Default)]
pub struct FakeActivation {
    active: BTreeMap<ModuleKey, BTreeSet<Id<Organization>>>,
}

impl FakeActivation {
    pub fn active_in(
        mut self,
        key: ModuleKey,
        orgs: impl IntoIterator<Item = Id<Organization>>,
    ) -> Self {
        self.active.entry(key).or_default().extend(orgs);
        self
    }
}

#[async_trait]
impl ModuleActivationReader for FakeActivation {
    async fn resolve(
        &self,
        org: Id<Organization>,
    ) -> Result<BTreeMap<ModuleKey, ModuleState>, RepositoryError> {
        Ok(self
            .active
            .iter()
            .map(|(key, orgs)| {
                let on = orgs.contains(&org);
                (
                    key.clone(),
                    ModuleState {
                        released: on,
                        enabled: on,
                    },
                )
            })
            .collect())
    }

    async fn active_orgs(
        &self,
        key: &ModuleKey,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        Ok(self.active.get(key).cloned().unwrap_or_default())
    }

    async fn released_orgs(
        &self,
        key: &ModuleKey,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        self.active_orgs(key).await
    }
}

/// Answers the declared defaults, except where `with` set a value for one organization.
pub struct FixedSettings {
    declaration: crate::settings::SettingsDeclaration,
    overrides: HashMap<(Id<Organization>, &'static str), serde_json::Value>,
}

impl FixedSettings {
    pub fn new(declaration: crate::settings::SettingsDeclaration) -> Self {
        Self {
            declaration,
            overrides: HashMap::new(),
        }
    }

    pub fn with<T: 'static, W: crate::settings::SettingWire>(
        mut self,
        org: Id<Organization>,
        setting: crate::settings::Setting<T, W>,
        value: T,
    ) -> Self {
        let stored = crate::settings::StoredLevel {
            organization_id: org,
            values: HashMap::from([(
                setting.key().to_string(),
                serde_json::to_value(setting.encode(&value)).unwrap_or_default(),
            )]),
        };
        for field in crate::settings::resolve(&self.declaration, &[stored], org)
            .expect("an override built from a valid value object resolves")
        {
            if field.key == setting.key() {
                self.overrides.insert((org, field.key), field.value);
            }
        }
        self
    }
}

#[async_trait]
impl crate::settings::ModuleSettingsReader for FixedSettings {
    async fn resolve(
        &self,
        org: Id<Organization>,
    ) -> Result<crate::settings::ResolvedSettings, RepositoryError> {
        let fields = crate::settings::resolve(&self.declaration, &[], org)?
            .into_iter()
            .map(|mut field| {
                if let Some(value) = self.overrides.get(&(org, field.key)) {
                    field.value = value.clone();
                }
                field
            })
            .collect::<Vec<_>>();
        Ok(fields.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_scope_outside_reach_is_refused_when_enforced() {
        let reachable = Id::<Organization>::new_v7();
        let ctx = AccessContext {
            hierarchy: OrgHierarchy::default(),
            ..AccessContext::unrestricted()
        };
        let caller = Caller {
            user_id: Uuid::now_v7(),
            scope: Some(reachable),
        };
        let fake = FakeAuthorizer::with(ctx);
        assert!(matches!(
            fake.context_for(caller).await,
            Err(ServiceError::InvalidOrganizationScope)
        ));
        assert!(
            FakeAuthorizer::unrestricted()
                .context_for(caller)
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn targets_record_the_lifecycle_calls_in_order() {
        let target = TargetRef {
            module: ModuleKey::new("m").unwrap(),
            kind: domain::target::TargetKind::new("k").unwrap(),
            id: Uuid::now_v7(),
        };
        let org = Id::new_v7();
        let targets = FakeTargets::default();
        targets.transferred(&target, org).await.unwrap();
        targets.deleted(&target).await.unwrap();
        assert_eq!(
            targets.calls(),
            vec![
                TargetCall::Transferred(target.clone(), org),
                TargetCall::Deleted(target),
            ]
        );
    }

    #[test]
    fn pagination_slices_and_keeps_the_total() {
        let page = paginate((1..=5).collect::<Vec<_>>(), Pagination::new(2, 2));
        assert_eq!(page.items, vec![3, 4]);
        assert_eq!(page.total, 5);
    }

    #[tokio::test]
    async fn fixed_settings_answer_the_defaults_and_one_override() {
        use crate::settings::{ModuleSettingsReader, Setting, SettingsDeclaration};
        const DEMAND: Setting<f64, f64> = Setting::new("demand", "l", Ok, |v| *v);
        let (org, other) = (Id::new_v7(), Id::new_v7());
        let fake = FixedSettings::new(SettingsDeclaration::new().field(DEMAND, 80.0).unwrap())
            .with(org, DEMAND, 50.0);
        assert_eq!(fake.resolve(org).await.unwrap().get(&DEMAND).unwrap(), 50.0);
        assert_eq!(
            fake.resolve(other).await.unwrap().get(&DEMAND).unwrap(),
            80.0
        );
    }
}
