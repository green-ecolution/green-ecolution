//! Uncached for the same reasons as `pg_settings`: small table, and no stale
//! values on other replicas.

use std::{collections::HashMap, sync::Arc};

use domain::{
    Id, RepositoryError,
    module::ModuleKey,
    organization::{Organization, OrganizationReader},
    settings::Patch,
};
use module_kit::settings::StoredLevel;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::settings_history::{SettingChange, record_setting_change};
use crate::service::module_settings::ModuleSettingsStore;

pub struct PgModuleSettings {
    pool: PgPool,
    organizations: Arc<dyn OrganizationReader>,
}

impl PgModuleSettings {
    pub fn new(pool: PgPool, organizations: Arc<dyn OrganizationReader>) -> Self {
        Self {
            pool,
            organizations,
        }
    }

    /// Root first, `target` last; an organization without values has an empty level.
    #[tracing::instrument(level = "debug", skip(self))]
    pub async fn chain(
        &self,
        module: &ModuleKey,
        target: Id<Organization>,
    ) -> Result<Vec<StoredLevel>, RepositoryError> {
        let hierarchy = self.organizations.hierarchy().await?;
        if !hierarchy.knows(target) {
            return Err(RepositoryError::NotFound);
        }
        let ancestors = hierarchy.ancestors_from_root(target);
        let ids: Vec<Uuid> = ancestors.iter().map(|id| id.value()).collect();

        let rows = sqlx::query!(
            r#"SELECT organization_id, key, value
               FROM module_settings
               WHERE module_key = $1 AND organization_id = ANY($2)"#,
            module.as_str(),
            &ids
        )
        .fetch_all(&self.pool)
        .await?;

        let mut by_org: HashMap<Uuid, HashMap<String, Value>> = HashMap::new();
        for row in rows {
            by_org
                .entry(row.organization_id)
                .or_default()
                .insert(row.key, row.value);
        }
        Ok(ancestors
            .into_iter()
            .map(|id| StoredLevel {
                organization_id: id,
                values: by_org.remove(&id.value()).unwrap_or_default(),
            })
            .collect())
    }

    #[tracing::instrument(level = "debug", skip(self, patches))]
    pub async fn apply(
        &self,
        module: &ModuleKey,
        org: Id<Organization>,
        patches: &[(&str, Patch<Value>)],
        actor: Option<Uuid>,
    ) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await?;

        let current: HashMap<String, Value> = sqlx::query!(
            r#"SELECT key, value FROM module_settings
               WHERE organization_id = $1 AND module_key = $2
               FOR UPDATE"#,
            org.value(),
            module.as_str(),
        )
        .fetch_all(&mut *tx)
        .await?
        .into_iter()
        .map(|row| (row.key, row.value))
        .collect();

        for (key, patch) in patches {
            let previous = current.get(*key).cloned();
            let new = match patch {
                Patch::Unchanged => continue,
                Patch::Clear => {
                    sqlx::query!(
                        r#"DELETE FROM module_settings
                           WHERE organization_id = $1 AND module_key = $2 AND key = $3"#,
                        org.value(),
                        module.as_str(),
                        key,
                    )
                    .execute(&mut *tx)
                    .await?;
                    None
                }
                Patch::Set(value) => {
                    sqlx::query!(
                        r#"INSERT INTO module_settings (organization_id, module_key, key, value)
                           VALUES ($1, $2, $3, $4)
                           ON CONFLICT (organization_id, module_key, key)
                           DO UPDATE SET value = EXCLUDED.value"#,
                        org.value(),
                        module.as_str(),
                        key,
                        value,
                    )
                    .execute(&mut *tx)
                    .await?;
                    Some(value.clone())
                }
            };
            record_setting_change(
                &mut tx,
                SettingChange {
                    organization: org,
                    module: Some(module),
                    key,
                    previous,
                    new,
                    actor,
                },
            )
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl ModuleSettingsStore for PgModuleSettings {
    async fn chain(
        &self,
        module: &ModuleKey,
        target: Id<Organization>,
    ) -> Result<Vec<StoredLevel>, RepositoryError> {
        PgModuleSettings::chain(self, module, target).await
    }

    async fn apply(
        &self,
        module: &ModuleKey,
        org: Id<Organization>,
        patches: &[(&str, Patch<Value>)],
        actor: Option<Uuid>,
    ) -> Result<(), RepositoryError> {
        PgModuleSettings::apply(self, module, org, patches, actor).await
    }
}
