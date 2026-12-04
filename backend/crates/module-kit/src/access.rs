use std::sync::Arc;

use domain::{
    Id,
    authorization::{AccessContext, Caller, EffectivePermissions, Permission, Visibility},
    module::{ModuleActivationReader, ModuleKey},
    organization::Organization,
    plugin::Plugin,
};

use crate::{error::ServiceError, ports::Authorizer};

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
