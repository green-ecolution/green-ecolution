use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use domain::{
    Id, RepositoryError,
    authorization::Visibility,
    module::{
        ModuleActivationOverview, ModuleActivationReader, ModuleActivationWriter, ModuleKey,
        ModuleKind, ModuleState, ResolvedModule, resolve_requirements,
    },
    organization::{Organization, OrganizationReader},
};

use crate::service::ServiceError;

pub struct ModuleListing {
    /// Modules released in at least one of the organizations asked for.
    pub released: BTreeSet<ModuleKey>,
    /// Active modules per organization; an organization without any is
    /// listed with an empty set, which tells "nothing active" from "not reachable".
    pub active: BTreeMap<Id<Organization>, BTreeSet<ModuleKey>>,
}

pub struct ModuleActivationService {
    reader: Arc<dyn ModuleActivationReader>,
    overview: Arc<dyn ModuleActivationOverview>,
    writer: Arc<dyn ModuleActivationWriter>,
    organizations: Arc<dyn OrganizationReader>,
    kinds: BTreeMap<ModuleKey, ModuleKind>,
    registered: BTreeSet<ModuleKey>,
}

impl ModuleActivationService {
    pub fn new(
        reader: Arc<dyn ModuleActivationReader>,
        overview: Arc<dyn ModuleActivationOverview>,
        writer: Arc<dyn ModuleActivationWriter>,
        organizations: Arc<dyn OrganizationReader>,
        kinds: BTreeMap<ModuleKey, ModuleKind>,
    ) -> Self {
        let registered = kinds.keys().cloned().collect();
        Self {
            reader,
            overview,
            writer,
            organizations,
            kinds,
            registered,
        }
    }

    pub fn registered(&self) -> &BTreeSet<ModuleKey> {
        &self.registered
    }

    pub fn kind_of(&self, key: &ModuleKey) -> Option<&ModuleKind> {
        self.kinds.get(key)
    }

    #[tracing::instrument(level = "debug", skip(self))]
    pub async fn states(
        &self,
        org: Id<Organization>,
    ) -> Result<BTreeMap<ModuleKey, ModuleState>, ServiceError> {
        Ok(self.reader.resolve(org).await?)
    }

    #[tracing::instrument(level = "debug", skip(self))]
    pub async fn detailed(
        &self,
        org: Id<Organization>,
    ) -> Result<BTreeMap<ModuleKey, ResolvedModule>, ServiceError> {
        Ok(self.overview.resolve_detailed(org).await?)
    }

    /// Whether `org` holds its own switches: a tenant or the root.
    #[tracing::instrument(level = "debug", skip(self))]
    pub async fn switchable(&self, org: Id<Organization>) -> Result<bool, ServiceError> {
        // The service's own hierarchy, not the one of the access context: the
        // demo bypass carries an empty one.
        let hierarchy = self.organizations.hierarchy().await?;
        if !hierarchy.knows(org) {
            return Err(RepositoryError::NotFound.into());
        }
        Ok(hierarchy.tenant_of(org).is_none_or(|tenant| tenant == org))
    }

    fn parse_keys(
        &self,
        changes: BTreeMap<String, bool>,
    ) -> Result<Vec<(ModuleKey, bool)>, ServiceError> {
        changes
            .into_iter()
            .map(|(raw, value)| {
                ModuleKey::new(&raw)
                    .ok()
                    .filter(|key| self.registered.contains(key))
                    .map(|key| (key, value))
                    .ok_or(ServiceError::ModuleUnknown { key: raw })
            })
            .collect()
    }

    /// Refuses the first requested `false` on a module that the own states
    /// after the whole request still need.
    fn ensure_not_stranded(
        &self,
        before: &BTreeMap<ModuleKey, ResolvedModule>,
        requested: &BTreeMap<ModuleKey, bool>,
        apply: fn(&mut ModuleState, bool),
        needed_by: fn(&ResolvedModule) -> &BTreeSet<ModuleKey>,
    ) -> Result<(), ServiceError> {
        let mut own: BTreeMap<ModuleKey, ModuleState> =
            before.iter().map(|(k, m)| (k.clone(), m.own)).collect();
        for (key, value) in requested {
            if let Some(state) = own.get_mut(key) {
                apply(state, *value);
            }
        }
        let after = resolve_requirements(&own, &self.kinds);
        for (key, value) in requested {
            if *value {
                continue;
            }
            let needing = after.get(key).map(needed_by).filter(|set| !set.is_empty());
            if let Some(needing) = needing {
                return Err(ServiceError::ModuleRequiredBy {
                    key: key.to_string(),
                    required_by: needing.iter().map(ToString::to_string).collect(),
                });
            }
        }
        Ok(())
    }

    /// Switches released modules of a tenant or the root. A locked module
    /// answers like an unknown one, so a client cannot probe what is locked.
    /// An inventory a task still needs cannot be switched off.
    #[tracing::instrument(level = "info", skip(self, changes))]
    pub async fn update(
        &self,
        org: Id<Organization>,
        changes: BTreeMap<String, bool>,
    ) -> Result<(), ServiceError> {
        let mut parsed: BTreeMap<ModuleKey, bool> = self.parse_keys(changes)?.into_iter().collect();

        if parsed.is_empty() {
            return Ok(());
        }
        if !self.switchable(org).await? {
            return Err(ServiceError::ModuleNotSwitchable);
        }

        let before = self.detailed(org).await?;
        for key in parsed.keys() {
            if !before.get(key).is_some_and(|m| m.effective.released) {
                return Err(ServiceError::ModuleUnknown {
                    key: key.to_string(),
                });
            }
        }
        parsed.retain(|key, enabled| before.get(key).map(|m| m.own.enabled) != Some(*enabled));
        if parsed.is_empty() {
            return Ok(());
        }
        self.ensure_not_stranded(
            &before,
            &parsed,
            |state, enabled| state.enabled = enabled,
            |module| &module.required_by_active,
        )?;
        Ok(self.writer.switch(org, &parsed).await?)
    }

    /// Every tenant with the state of each registered module, for the release table.
    #[tracing::instrument(level = "debug", skip(self))]
    pub async fn releases(
        &self,
    ) -> Result<BTreeMap<Id<Organization>, BTreeMap<ModuleKey, ResolvedModule>>, ServiceError> {
        Ok(self.overview.tenants_detailed().await?)
    }

    /// Releases (`true`) or locks (`false`) modules for a tenant. Locking keeps
    /// the tenant's own switch, so a later release restores it. An inventory a
    /// released task builds on cannot be locked.
    #[tracing::instrument(level = "info", skip(self, changes))]
    pub async fn release(
        &self,
        tenant: Id<Organization>,
        changes: BTreeMap<String, bool>,
    ) -> Result<BTreeMap<ModuleKey, ResolvedModule>, ServiceError> {
        let mut parsed: BTreeMap<ModuleKey, bool> = self.parse_keys(changes)?.into_iter().collect();

        let hierarchy = self.organizations.hierarchy().await?;
        if !hierarchy.knows(tenant) {
            return Err(RepositoryError::NotFound.into());
        }
        if hierarchy.tenant_of(tenant) != Some(tenant) {
            return Err(ServiceError::ModuleNotATenant);
        }

        let before = self.detailed(tenant).await?;
        parsed.retain(|key, release| before.get(key).map(|m| m.own.released) != Some(*release));
        if !parsed.is_empty() {
            // Only `released` matters for the check: the first release's
            // switch-on cannot change which inventories are still needed.
            self.ensure_not_stranded(
                &before,
                &parsed,
                |state, released| state.released = released,
                |module| &module.required_by_released,
            )?;
            self.writer.release(tenant, &parsed).await?;
        }
        self.detailed(tenant).await
    }

    #[tracing::instrument(level = "debug", skip(self))]
    pub async fn listing(&self, reachable: &Visibility) -> Result<ModuleListing, ServiceError> {
        let orgs: BTreeSet<Id<Organization>> = match reachable {
            Visibility::Unrestricted => self
                .organizations
                .all()
                .await?
                .into_iter()
                .map(|o| o.id)
                .collect(),
            Visibility::Only(ids) => ids.iter().copied().collect(),
        };
        let mut active: BTreeMap<Id<Organization>, BTreeSet<ModuleKey>> =
            orgs.iter().map(|id| (*id, BTreeSet::new())).collect();
        let mut released = BTreeSet::new();
        for key in &self.registered {
            if !self.reader.released_orgs(key).await?.is_disjoint(&orgs) {
                released.insert(key.clone());
            }
            for org in self.reader.active_orgs(key).await? {
                if let Some(keys) = active.get_mut(&org) {
                    keys.insert(key.clone());
                }
            }
        }
        Ok(ModuleListing { released, active })
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, sync::Mutex};

    use async_trait::async_trait;
    use domain::authorization::OrgHierarchy;

    use super::*;

    const ON: ModuleState = ModuleState {
        released: true,
        enabled: true,
    };
    const LOCKED: ModuleState = ModuleState {
        released: false,
        enabled: false,
    };

    type Switched = Vec<(Id<Organization>, BTreeMap<ModuleKey, bool>)>;

    struct Fake {
        hierarchy: OrgHierarchy,
        states: Mutex<BTreeMap<ModuleKey, ModuleState>>,
        kinds: BTreeMap<ModuleKey, ModuleKind>,
        switched: Mutex<Switched>,
        released: Mutex<Switched>,
    }

    #[async_trait]
    impl ModuleActivationOverview for Fake {
        async fn resolve_detailed(
            &self,
            _org: Id<Organization>,
        ) -> Result<BTreeMap<ModuleKey, ResolvedModule>, RepositoryError> {
            Ok(resolve_requirements(
                &self.states.lock().unwrap(),
                &self.kinds,
            ))
        }
        async fn tenants_detailed(
            &self,
        ) -> Result<BTreeMap<Id<Organization>, BTreeMap<ModuleKey, ResolvedModule>>, RepositoryError>
        {
            Ok(BTreeMap::new())
        }
    }

    #[async_trait]
    impl ModuleActivationReader for Fake {
        async fn resolve(
            &self,
            _org: Id<Organization>,
        ) -> Result<BTreeMap<ModuleKey, ModuleState>, RepositoryError> {
            Ok(
                resolve_requirements(&self.states.lock().unwrap(), &self.kinds)
                    .into_iter()
                    .map(|(key, module)| (key, module.effective))
                    .collect(),
            )
        }
        async fn active_orgs(
            &self,
            _key: &ModuleKey,
        ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
            Ok(BTreeSet::new())
        }
        async fn released_orgs(
            &self,
            _key: &ModuleKey,
        ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
            Ok(BTreeSet::new())
        }
        async fn tenants(
            &self,
        ) -> Result<BTreeMap<Id<Organization>, BTreeMap<ModuleKey, ModuleState>>, RepositoryError>
        {
            Ok(BTreeMap::new())
        }
    }

    #[async_trait]
    impl ModuleActivationWriter for Fake {
        async fn switch(
            &self,
            holder: Id<Organization>,
            changes: &BTreeMap<ModuleKey, bool>,
        ) -> Result<(), RepositoryError> {
            self.switched
                .lock()
                .unwrap()
                .push((holder, changes.clone()));
            Ok(())
        }
        async fn release(
            &self,
            tenant: Id<Organization>,
            changes: &BTreeMap<ModuleKey, bool>,
        ) -> Result<(), RepositoryError> {
            self.released
                .lock()
                .unwrap()
                .push((tenant, changes.clone()));
            Ok(())
        }
    }

    #[async_trait]
    impl OrganizationReader for Fake {
        async fn all(&self) -> Result<Vec<Organization>, RepositoryError> {
            Ok(Vec::new())
        }
        async fn by_id(&self, _id: Id<Organization>) -> Result<Organization, RepositoryError> {
            Err(RepositoryError::NotFound)
        }
        async fn hierarchy(&self) -> Result<OrgHierarchy, RepositoryError> {
            Ok(self.hierarchy.clone())
        }
        async fn member_counts(&self) -> Result<HashMap<Id<Organization>, i64>, RepositoryError> {
            Ok(HashMap::new())
        }
        async fn resource_counts(
            &self,
        ) -> Result<
            HashMap<Id<Organization>, domain::organization::OrganizationResourceCounts>,
            RepositoryError,
        > {
            Ok(HashMap::new())
        }
    }

    fn key(raw: &str) -> ModuleKey {
        ModuleKey::new(raw).unwrap()
    }

    struct Setup {
        fake: Arc<Fake>,
        service: ModuleActivationService,
        root: Id<Organization>,
        tenant: Id<Organization>,
        sub: Id<Organization>,
    }

    fn setup(states: &[(&str, ModuleState)]) -> Setup {
        setup_with_kinds(states, &[])
    }

    fn setup_with_kinds(states: &[(&str, ModuleState)], tasks: &[(&str, &str)]) -> Setup {
        let kinds: BTreeMap<ModuleKey, ModuleKind> = states
            .iter()
            .map(|(k, _)| {
                let kind = tasks.iter().find(|(task, _)| task == k).map_or(
                    ModuleKind::Inventory,
                    |(_, inventory)| ModuleKind::Task {
                        builds_on: Some(key(inventory)),
                    },
                );
                (key(k), kind)
            })
            .collect();
        let root = Id::new_v7();
        let tenant = Id::new_v7();
        let sub = Id::new_v7();
        let fake = Arc::new(Fake {
            hierarchy: OrgHierarchy::from_pairs([
                (root, None),
                (tenant, Some(root)),
                (sub, Some(tenant)),
            ]),
            states: Mutex::new(states.iter().map(|(k, s)| (key(k), *s)).collect()),
            kinds: kinds.clone(),
            switched: Mutex::new(Vec::new()),
            released: Mutex::new(Vec::new()),
        });
        let service = ModuleActivationService::new(
            fake.clone(),
            fake.clone(),
            fake.clone(),
            fake.clone(),
            kinds,
        );
        Setup {
            fake,
            service,
            root,
            tenant,
            sub,
        }
    }

    fn change(raw: &str, enabled: bool) -> BTreeMap<String, bool> {
        BTreeMap::from([(raw.to_string(), enabled)])
    }

    #[tokio::test]
    async fn a_sub_organization_cannot_switch() {
        let s = setup(&[("alpha", ON)]);
        let err = s.service.update(s.sub, change("alpha", false)).await;
        assert!(matches!(err, Err(ServiceError::ModuleNotSwitchable)));
        assert!(s.fake.switched.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_locked_module_answers_like_an_unknown_one() {
        let s = setup(&[("alpha", LOCKED)]);
        let err = s.service.update(s.tenant, change("alpha", true)).await;
        assert!(matches!(err, Err(ServiceError::ModuleUnknown { key }) if key == "alpha"));
        let err = s.service.update(s.tenant, change("ghost", true)).await;
        assert!(matches!(err, Err(ServiceError::ModuleUnknown { .. })));
    }

    #[tokio::test]
    async fn the_same_value_writes_nothing() {
        let s = setup(&[("alpha", ON)]);
        s.service
            .update(s.tenant, change("alpha", true))
            .await
            .unwrap();
        assert!(s.fake.switched.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_changed_value_is_written_for_the_tenant_and_the_root() {
        let s = setup(&[("alpha", ON)]);
        s.service
            .update(s.tenant, change("alpha", false))
            .await
            .unwrap();
        s.service
            .update(s.root, change("alpha", false))
            .await
            .unwrap();
        let switched = s.fake.switched.lock().unwrap();
        assert_eq!(switched.len(), 2);
        assert_eq!(switched[0].0, s.tenant);
        assert_eq!(switched[1].0, s.root);
        assert_eq!(switched[0].1, BTreeMap::from([(key("alpha"), false)]));
    }

    #[tokio::test]
    async fn an_unknown_organization_is_not_found() {
        let s = setup(&[("alpha", ON)]);
        let err = s.service.switchable(Id::new_v7()).await;
        assert!(matches!(
            err,
            Err(ServiceError::Repository(RepositoryError::NotFound))
        ));
    }

    const OFF: ModuleState = ModuleState {
        released: true,
        enabled: false,
    };

    fn required_by(err: Result<(), ServiceError>) -> (String, Vec<String>) {
        match err {
            Err(ServiceError::ModuleRequiredBy { key, required_by }) => (key, required_by),
            other => panic!("expected ModuleRequiredBy, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn switching_off_an_inventory_under_an_active_task_is_refused() {
        let s = setup_with_kinds(&[("stock", ON), ("chore", ON)], &[("chore", "stock")]);
        let err = s.service.update(s.tenant, change("stock", false)).await;
        assert_eq!(
            required_by(err),
            ("stock".to_string(), vec!["chore".to_string()])
        );
        assert!(s.fake.switched.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn locking_an_inventory_under_a_released_task_is_refused() {
        let s = setup_with_kinds(&[("stock", ON), ("chore", OFF)], &[("chore", "stock")]);
        let err = s
            .service
            .release(s.tenant, change("stock", false))
            .await
            .map(|_| ());
        assert_eq!(
            required_by(err),
            ("stock".to_string(), vec!["chore".to_string()])
        );
        assert!(s.fake.released.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn task_and_inventory_off_in_one_request_pass() {
        let s = setup_with_kinds(&[("stock", ON), ("chore", ON)], &[("chore", "stock")]);
        let changes = BTreeMap::from([("stock".to_string(), false), ("chore".to_string(), false)]);
        s.service.update(s.tenant, changes).await.unwrap();
        assert_eq!(
            s.fake.switched.lock().unwrap()[0].1,
            BTreeMap::from([(key("stock"), false), (key("chore"), false)])
        );
    }

    #[tokio::test]
    async fn switching_on_a_carried_inventory_stores_the_own_switch() {
        let s = setup_with_kinds(&[("stock", OFF), ("chore", ON)], &[("chore", "stock")]);
        s.service
            .update(s.tenant, change("stock", true))
            .await
            .unwrap();
        assert_eq!(
            s.fake.switched.lock().unwrap()[0].1,
            BTreeMap::from([(key("stock"), true)])
        );
    }

    #[tokio::test]
    async fn a_carried_inventory_is_switchable_although_its_own_row_is_locked() {
        let s = setup_with_kinds(&[("stock", LOCKED), ("chore", ON)], &[("chore", "stock")]);
        s.service
            .update(s.tenant, change("stock", true))
            .await
            .unwrap();
        assert_eq!(s.fake.switched.lock().unwrap().len(), 1);
    }
}
