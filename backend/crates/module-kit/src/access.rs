use std::sync::Arc;

use domain::{
    Id, RepositoryError,
    authorization::{
        AccessContext, Action, Caller, EffectivePermissions, Permission, ResourceKey, Visibility,
    },
    module::{ModuleActivationReader, ModuleKey},
    organization::Organization,
    plugin::Plugin,
};
use uuid::Uuid;

use crate::{
    error::ServiceError,
    http::scope::resolve_target_org,
    ports::{Authorizer, UserDirectory},
};

/// The one place a module asks "may this user do this here". It adds the
/// module's activation to the permission check so no module can forget it.
#[derive(Clone)]
pub struct ModuleAccess {
    key: ModuleKey,
    authorization: Arc<dyn Authorizer>,
    activation: Arc<dyn ModuleActivationReader>,
}

impl ModuleAccess {
    pub fn new(
        key: ModuleKey,
        authorization: Arc<dyn Authorizer>,
        activation: Arc<dyn ModuleActivationReader>,
    ) -> Self {
        Self {
            key,
            authorization,
            activation,
        }
    }

    pub fn key(&self) -> &ModuleKey {
        &self.key
    }

    pub(crate) fn authorization(&self) -> Arc<dyn Authorizer> {
        self.authorization.clone()
    }

    pub(crate) fn activation(&self) -> Arc<dyn ModuleActivationReader> {
        self.activation.clone()
    }

    pub async fn ensure_active(&self, org: Id<Organization>) -> Result<(), ServiceError> {
        ensure_module_active(self.activation.as_ref(), &self.key, org).await
    }

    /// Route gate: the module must be released in at least one organization the
    /// caller reaches. Whether it is switched on is checked per organization.
    pub async fn ensure_released(&self, caller: Caller) -> Result<(), ServiceError> {
        let reachable = self
            .authorization
            .context_for(caller)
            .await?
            .reachable_orgs();
        let released = self.activation.released_orgs(&self.key).await?;
        let reached = match reachable {
            Visibility::Unrestricted => !released.is_empty(),
            Visibility::Only(ids) => !ids.is_disjoint(&released),
        };
        if reached {
            Ok(())
        } else {
            Err(ServiceError::ModuleDisabled {
                module: self.key.to_string(),
            })
        }
    }

    pub async fn require_write(
        &self,
        caller: Caller,
        permission: Permission,
        org: Id<Organization>,
    ) -> Result<(), ServiceError> {
        self.authorization.require(caller, permission, org).await?;
        ensure_module_active(self.activation.as_ref(), &self.key, org).await
    }

    /// Never `Unrestricted`: even the demo bypass only sees organizations in
    /// which the module is active.
    pub async fn visible_orgs(
        &self,
        caller: Caller,
        permission: Permission,
    ) -> Result<Visibility, ServiceError> {
        let visible = self
            .authorization
            .visible_orgs_for(caller, permission)
            .await?;
        let active = self.activation.active_orgs(&self.key).await?;
        Ok(Visibility::Only(match visible {
            Visibility::Unrestricted => active,
            Visibility::Only(ids) => ids.intersection(&active).copied().collect(),
        }))
    }
}

/// The access rule for a module's objects of one resource. Without the read
/// right in an existing object's organization, read, update, delete and
/// transfer answer 404 before any 403, so existence cannot be probed; with
/// it, a write where the module is off answers 403 `module.disabled`, a
/// missing write right 403. Create and a transfer's target answer 403 only.
#[derive(Clone)]
pub struct ObjectAccess {
    access: ModuleAccess,
    users: Arc<dyn UserDirectory>,
    resource: ResourceKey,
}

impl ObjectAccess {
    pub fn new(access: ModuleAccess, users: Arc<dyn UserDirectory>, resource: ResourceKey) -> Self {
        Self {
            access,
            users,
            resource,
        }
    }

    /// Organizations whose objects a list may show: readable and with the module on.
    pub async fn list(&self, caller: Caller) -> Result<Visibility, ServiceError> {
        self.access
            .visible_orgs(caller, self.permission(Action::Read))
            .await
    }

    /// An object in an organization where the module is off reads as 404 like
    /// an invisible one.
    pub async fn read(&self, caller: Caller, owner: Id<Organization>) -> Result<(), ServiceError> {
        if self.list(caller).await?.allows(owner) {
            Ok(())
        } else {
            Err(RepositoryError::NotFound.into())
        }
    }

    /// Returns the organization the new object belongs to.
    pub async fn create(
        &self,
        caller: Caller,
        requested: Option<Uuid>,
    ) -> Result<Id<Organization>, ServiceError> {
        let org = resolve_target_org(
            self.users.as_ref(),
            self.access.authorization.as_ref(),
            caller,
            requested,
        )
        .await?;
        self.access
            .require_write(caller, self.permission(Action::Create), org)
            .await?;
        Ok(org)
    }

    pub async fn update(
        &self,
        caller: Caller,
        owner: Id<Organization>,
    ) -> Result<(), ServiceError> {
        self.write(caller, Action::Update, owner).await
    }

    pub async fn delete(
        &self,
        caller: Caller,
        owner: Id<Organization>,
    ) -> Result<(), ServiceError> {
        self.write(caller, Action::Delete, owner).await
    }

    /// Moving an object writes in both organizations, so both need the update
    /// right and the module.
    pub async fn transfer(
        &self,
        caller: Caller,
        owner: Id<Organization>,
        target: Id<Organization>,
    ) -> Result<(), ServiceError> {
        self.write(caller, Action::Update, owner).await?;
        self.access
            .require_write(caller, self.permission(Action::Update), target)
            .await
    }

    async fn write(
        &self,
        caller: Caller,
        action: Action,
        owner: Id<Organization>,
    ) -> Result<(), ServiceError> {
        let readable = self
            .access
            .authorization
            .context_for(caller)
            .await?
            .allows_in(self.permission(Action::Read), owner);
        if !readable {
            return Err(RepositoryError::NotFound.into());
        }
        self.access
            .require_write(caller, self.permission(action), owner)
            .await
    }

    fn permission(&self, action: Action) -> Permission {
        Permission::new(self.resource, action)
    }
}

pub async fn ensure_module_active(
    activation: &dyn ModuleActivationReader,
    module: &ModuleKey,
    org: Id<Organization>,
) -> Result<(), ServiceError> {
    let active = activation
        .resolve(org)
        .await?
        .get(module)
        .is_some_and(|state| state.active());
    if active {
        Ok(())
    } else {
        Err(ServiceError::ModuleDisabled {
            module: module.to_string(),
        })
    }
}

/// The plugin's own access context: exactly the grants it was installed with,
/// scoped to its organization subtree. A plugin key carries no user identity,
/// so this does not go through [`Authorizer::context_for`].
pub async fn plugin_access_context(
    plugin: &Plugin,
    authorization: &dyn Authorizer,
) -> Result<AccessContext, ServiceError> {
    Ok(AccessContext {
        permissions: EffectivePermissions::from_grants(vec![(
            plugin.organization_id(),
            plugin.permissions().clone(),
        )]),
        hierarchy: authorization.hierarchy().await?,
        scope: None,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use domain::{
        Id,
        authorization::{Action, Caller, Permission, ResourceKey, Visibility},
        module::ModuleKey,
    };
    use uuid::Uuid;

    use super::ModuleAccess;
    use crate::fakes::{AlwaysActive, FakeAuthorizer};

    #[tokio::test]
    async fn visible_orgs_is_never_unrestricted() {
        let key = ModuleKey::new("alpha").unwrap();
        let a = Id::new(Uuid::now_v7());
        let access = ModuleAccess::new(
            key.clone(),
            Arc::new(FakeAuthorizer::unrestricted()),
            Arc::new(AlwaysActive::new(key, [a])),
        );
        let caller = Caller {
            user_id: Uuid::nil(),
            scope: None,
        };

        let visible = access
            .visible_orgs(
                caller,
                Permission::new(ResourceKey::declare("thing"), Action::Read),
            )
            .await
            .unwrap();

        assert_eq!(visible, Visibility::Only([a].into()));
    }
}

#[cfg(test)]
mod object_access_tests {
    use std::{collections::BTreeSet, sync::Arc};

    use domain::{
        Id, RepositoryError,
        authorization::{
            AccessContext, Action, Caller, EffectivePermissions, OrgHierarchy, Permission,
            ResourceKey, Visibility,
        },
        module::ModuleKey,
        organization::Organization,
    };
    use uuid::Uuid;

    use super::{ModuleAccess, ObjectAccess};
    use crate::{
        error::{AuthError, ServiceError},
        fakes::{ActiveOnly, FakeAuthorizer, FakeUsers},
    };

    const THING: ResourceKey = ResourceKey::declare("thing");

    struct Orgs {
        a: Id<Organization>,
        b: Id<Organization>,
        c: Id<Organization>,
    }

    fn orgs() -> Orgs {
        Orgs {
            a: Id::new_v7(),
            b: Id::new_v7(),
            c: Id::new_v7(),
        }
    }

    fn context(orgs: &Orgs, grants: &[(Id<Organization>, &[Action])]) -> AccessContext {
        AccessContext {
            permissions: EffectivePermissions::from_grants(
                grants
                    .iter()
                    .map(|(org, actions)| {
                        let perms: BTreeSet<Permission> = actions
                            .iter()
                            .map(|action| Permission::new(THING, *action))
                            .collect();
                        (*org, perms)
                    })
                    .collect(),
            ),
            hierarchy: OrgHierarchy::from_pairs([(orgs.a, None), (orgs.b, None), (orgs.c, None)]),
            scope: None,
        }
    }

    /// Read and update in `a` and `b`, update only in `c`.
    fn default_context(orgs: &Orgs) -> AccessContext {
        context(
            orgs,
            &[
                (orgs.a, &[Action::Read, Action::Update]),
                (orgs.b, &[Action::Read, Action::Update]),
                (orgs.c, &[Action::Update]),
            ],
        )
    }

    /// `a`, `b` and `c` released, the module switched on in `a` and `c`.
    fn object_access(orgs: &Orgs, authorizer: FakeAuthorizer, users: FakeUsers) -> ObjectAccess {
        let key = ModuleKey::new("alpha").unwrap();
        let access = ModuleAccess::new(
            key.clone(),
            Arc::new(authorizer),
            Arc::new(ActiveOnly::new(
                key,
                [orgs.a, orgs.b, orgs.c],
                [orgs.a, orgs.c],
            )),
        );
        ObjectAccess::new(access, Arc::new(users), THING)
    }

    fn caller() -> Caller {
        Caller {
            user_id: Uuid::now_v7(),
            scope: None,
        }
    }

    #[tokio::test]
    async fn read_hides_an_object_where_the_module_is_off() {
        let orgs = orgs();
        let access = object_access(
            &orgs,
            FakeAuthorizer::with(default_context(&orgs)),
            FakeUsers::default(),
        );

        let result = access.read(caller(), orgs.b).await;

        assert!(
            matches!(
                result,
                Err(ServiceError::Repository(RepositoryError::NotFound))
            ),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn update_where_the_module_is_off_is_module_disabled() {
        let orgs = orgs();
        let access = object_access(
            &orgs,
            FakeAuthorizer::with(default_context(&orgs)),
            FakeUsers::default(),
        );

        let result = access.update(caller(), orgs.b).await;

        assert!(
            matches!(result, Err(ServiceError::ModuleDisabled { .. })),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn update_without_read_is_not_found() {
        let orgs = orgs();
        let access = object_access(
            &orgs,
            FakeAuthorizer::with(default_context(&orgs)),
            FakeUsers::default(),
        );

        let result = access.update(caller(), orgs.c).await;

        assert!(
            matches!(
                result,
                Err(ServiceError::Repository(RepositoryError::NotFound))
            ),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn update_without_read_is_not_found_even_where_the_module_is_off() {
        let orgs = orgs();
        let only_a = context(&orgs, &[(orgs.a, &[Action::Read, Action::Update])]);
        let access = object_access(&orgs, FakeAuthorizer::with(only_a), FakeUsers::default());

        let result = access.update(caller(), orgs.b).await;

        assert!(
            matches!(
                result,
                Err(ServiceError::Repository(RepositoryError::NotFound))
            ),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn transfer_checks_the_source_before_the_target() {
        let orgs = orgs();
        let access = object_access(
            &orgs,
            FakeAuthorizer::with(default_context(&orgs)),
            FakeUsers::default(),
        );

        let result = access.transfer(caller(), orgs.c, orgs.b).await;

        assert!(
            matches!(
                result,
                Err(ServiceError::Repository(RepositoryError::NotFound))
            ),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn update_without_the_right_is_forbidden() {
        let orgs = orgs();
        let read_only = context(&orgs, &[(orgs.a, &[Action::Read])]);
        let access = object_access(&orgs, FakeAuthorizer::with(read_only), FakeUsers::default());

        let result = access.update(caller(), orgs.a).await;

        assert!(
            matches!(result, Err(ServiceError::Auth(AuthError::Forbidden))),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn delete_needs_its_own_right() {
        let orgs = orgs();
        let access = object_access(
            &orgs,
            FakeAuthorizer::with(default_context(&orgs)),
            FakeUsers::default(),
        );

        let result = access.delete(caller(), orgs.a).await;

        assert!(
            matches!(result, Err(ServiceError::Auth(AuthError::Forbidden))),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn update_with_read_and_the_right_where_the_module_is_on_passes() {
        let orgs = orgs();
        let access = object_access(
            &orgs,
            FakeAuthorizer::with(default_context(&orgs)),
            FakeUsers::default(),
        );

        assert!(access.read(caller(), orgs.a).await.is_ok());
        assert!(access.update(caller(), orgs.a).await.is_ok());
    }

    #[tokio::test]
    async fn transfer_needs_the_module_in_the_target() {
        let orgs = orgs();
        let access = object_access(
            &orgs,
            FakeAuthorizer::with(default_context(&orgs)),
            FakeUsers::default(),
        );

        let result = access.transfer(caller(), orgs.a, orgs.b).await;

        assert!(
            matches!(result, Err(ServiceError::ModuleDisabled { .. })),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn transfer_needs_the_update_right_in_the_target() {
        let orgs = orgs();
        let only_a = context(&orgs, &[(orgs.a, &[Action::Read, Action::Update])]);
        let access = object_access(&orgs, FakeAuthorizer::with(only_a), FakeUsers::default());

        let result = access.transfer(caller(), orgs.a, orgs.c).await;

        assert!(
            matches!(result, Err(ServiceError::Auth(AuthError::Forbidden))),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn create_falls_back_to_the_callers_organization() {
        let orgs = orgs();
        let caller = caller();
        let creator = context(&orgs, &[(orgs.a, &[Action::Create])]);
        let access = object_access(
            &orgs,
            FakeAuthorizer::with(creator),
            FakeUsers::default().with(caller.user_id, orgs.a),
        );

        let org = access.create(caller, None).await.unwrap();

        assert_eq!(org, orgs.a);
    }

    #[tokio::test]
    async fn create_where_the_module_is_off_is_module_disabled() {
        let orgs = orgs();
        let creator = context(&orgs, &[(orgs.b, &[Action::Create])]);
        let access = object_access(&orgs, FakeAuthorizer::with(creator), FakeUsers::default());

        let result = access.create(caller(), Some(orgs.b.value())).await;

        assert!(
            matches!(result, Err(ServiceError::ModuleDisabled { .. })),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn the_bypass_still_respects_the_switch() {
        let orgs = orgs();
        let access = object_access(&orgs, FakeAuthorizer::unrestricted(), FakeUsers::default());

        let visible = access.list(caller()).await.unwrap();
        let result = access.update(caller(), orgs.b).await;

        assert_eq!(visible, Visibility::Only([orgs.a, orgs.c].into()));
        assert!(
            matches!(result, Err(ServiceError::ModuleDisabled { .. })),
            "{result:?}"
        );
    }
}
