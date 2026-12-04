//! The settings modules declare: one store, one inheritance, one endpoint.

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use domain::{
    Id, RepositoryError,
    authorization::{Action, Caller, Permission, ResourceKey},
    module::ModuleKey,
    organization::Organization,
    settings::Patch,
};
use module_kit::{
    access::ModuleAccess,
    ports::Authorizer,
    settings::{
        FieldResolution, ModuleSettingsReader, ResolvedSettings, SettingsDeclaration, StoredLevel,
        resolve, settle,
    },
};
use serde_json::Value;
use uuid::Uuid;

use super::ServiceError;

#[async_trait]
pub trait ModuleSettingsStore: Send + Sync {
    /// Root first, `target` last; `NotFound` for an unknown organization.
    async fn chain(
        &self,
        module: &ModuleKey,
        target: Id<Organization>,
    ) -> Result<Vec<StoredLevel>, RepositoryError>;
    /// Writes the patches and one history entry per changed key, atomically.
    async fn apply(
        &self,
        module: &ModuleKey,
        org: Id<Organization>,
        patches: &[(&str, Patch<Value>)],
        actor: Option<Uuid>,
    ) -> Result<(), RepositoryError>;
}

/// Modules without a declared setting are left out, so their key answers 404.
#[derive(Default)]
pub struct ModuleSettingsCatalog {
    declarations: HashMap<ModuleKey, Arc<SettingsDeclaration>>,
}

impl ModuleSettingsCatalog {
    pub fn insert(&mut self, module: ModuleKey, declaration: SettingsDeclaration) {
        if !declaration.is_empty() {
            self.declarations.insert(module, Arc::new(declaration));
        }
    }

    pub fn get(&self, module: &ModuleKey) -> Option<&Arc<SettingsDeclaration>> {
        self.declarations.get(module)
    }
}

pub struct ModuleSettingsService {
    catalog: ModuleSettingsCatalog,
    store: Arc<dyn ModuleSettingsStore>,
    authorization: Arc<dyn Authorizer>,
    access: HashMap<ModuleKey, ModuleAccess>,
}

impl ModuleSettingsService {
    pub fn new(
        catalog: ModuleSettingsCatalog,
        store: Arc<dyn ModuleSettingsStore>,
        authorization: Arc<dyn Authorizer>,
        access: HashMap<ModuleKey, ModuleAccess>,
    ) -> Self {
        Self {
            catalog,
            store,
            authorization,
            access,
        }
    }

    /// The typed reader a module gets in its `ModuleContext`.
    pub fn reader_for(&self, module: &ModuleKey) -> Arc<dyn ModuleSettingsReader> {
        Arc::new(ScopedModuleSettings {
            module: module.clone(),
            declaration: self.catalog.get(module).cloned(),
            store: self.store.clone(),
        })
    }

    fn lookup(
        &self,
        module: &str,
    ) -> Result<(ModuleKey, &SettingsDeclaration, &ModuleAccess), ServiceError> {
        let not_found = || ServiceError::Repository(RepositoryError::NotFound);
        let key = ModuleKey::new(module).map_err(|_| not_found())?;
        let declaration = self.catalog.get(&key).ok_or_else(not_found)?;
        let access = self.access.get(&key).ok_or_else(not_found)?;
        Ok((key, declaration, access))
    }

    #[tracing::instrument(level = "info", skip(self))]
    pub async fn read(
        &self,
        caller: Caller,
        module: &str,
        org: Id<Organization>,
    ) -> Result<Vec<FieldResolution>, ServiceError> {
        let (key, declaration, access) = self.lookup(module)?;
        access.ensure_released(caller).await?;
        self.authorization
            .require(
                caller,
                Permission::new(ResourceKey::SETTING, Action::Read),
                org,
            )
            .await?;
        let chain = self.store.chain(&key, org).await?;
        Ok(resolve(declaration, &chain, org)?)
    }

    /// A value equal to the inherited one is dropped, `null` leaves a field as it is.
    #[tracing::instrument(level = "info", skip(self, submitted))]
    pub async fn update(
        &self,
        caller: Caller,
        module: &str,
        org: Id<Organization>,
        submitted: HashMap<String, Option<Value>>,
    ) -> Result<Vec<FieldResolution>, ServiceError> {
        let (key, declaration, access) = self.lookup(module)?;
        let actor = (!caller.user_id.is_nil()).then_some(caller.user_id);
        access
            .require_write(
                caller,
                Permission::new(ResourceKey::SETTING, Action::Update),
                org,
            )
            .await?;
        let chain = self.store.chain(&key, org).await?;
        let current = resolve(declaration, &chain, org)?;
        let patches = settle(declaration, &current, submitted)?;
        if patches.is_empty() {
            return Ok(current);
        }
        self.store.apply(&key, org, &patches, actor).await?;
        let chain = self.store.chain(&key, org).await?;
        Ok(resolve(declaration, &chain, org)?)
    }
}

struct ScopedModuleSettings {
    module: ModuleKey,
    declaration: Option<Arc<SettingsDeclaration>>,
    store: Arc<dyn ModuleSettingsStore>,
}

#[async_trait]
impl ModuleSettingsReader for ScopedModuleSettings {
    async fn resolve(&self, org: Id<Organization>) -> Result<ResolvedSettings, RepositoryError> {
        let Some(declaration) = &self.declaration else {
            return Ok(ResolvedSettings::default());
        };
        let chain = self.store.chain(&self.module, org).await?;
        Ok(resolve(declaration, &chain, org)?.into())
    }
}

#[cfg(test)]
mod tests {
    use module_kit::settings::Setting;

    use super::*;

    const DEMAND: Setting<f64, f64> = Setting::new("demand", "l", Ok, |v| *v);

    #[test]
    fn a_module_without_settings_is_not_listed() {
        let mut catalog = ModuleSettingsCatalog::default();
        let (alpha, beta) = (
            ModuleKey::new("alpha").unwrap(),
            ModuleKey::new("beta").unwrap(),
        );
        catalog.insert(alpha.clone(), SettingsDeclaration::new());
        catalog.insert(
            beta.clone(),
            SettingsDeclaration::new().field(DEMAND, 80.0).unwrap(),
        );
        assert!(catalog.get(&alpha).is_none());
        assert!(catalog.get(&beta).is_some());
    }
}
