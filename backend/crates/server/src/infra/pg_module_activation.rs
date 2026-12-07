use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use async_trait::async_trait;
use domain::{
    Id, RepositoryError,
    authorization::OrgHierarchy,
    module::{
        ModuleActivationOverview, ModuleActivationReader, ModuleActivationWriter, ModuleKey,
        ModuleKind, ModuleState, RegisteredModule, ResolvedModule, SwitchHolder, module_state,
        resolve_requirements,
    },
    organization::{Organization, OrganizationReader},
};
use sqlx::PgPool;

pub struct PgModuleActivationRepository {
    pool: PgPool,
    org_reader: Arc<dyn OrganizationReader>,
    registered: BTreeMap<ModuleKey, RegisteredModule>,
    kinds: BTreeMap<ModuleKey, ModuleKind>,
}

/// Everything a resolution needs, loaded once per call. Organization trees
/// have dozens of nodes, so folding in memory beats a recursive query.
struct Snapshot {
    hierarchy: OrgHierarchy,
    rows: HashMap<Id<Organization>, BTreeMap<ModuleKey, ModuleState>>,
}

impl Snapshot {
    fn resolved(
        &self,
        registered: &BTreeMap<ModuleKey, RegisteredModule>,
        kinds: &BTreeMap<ModuleKey, ModuleKind>,
        org: Id<Organization>,
    ) -> BTreeMap<ModuleKey, ResolvedModule> {
        let (holder, kind) = match self.hierarchy.tenant_of(org) {
            Some(tenant) => (tenant, SwitchHolder::Tenant),
            None => (org, SwitchHolder::Root),
        };
        let own = registered
            .iter()
            .map(|(key, module)| {
                let row = self.rows.get(&holder).and_then(|m| m.get(key)).copied();
                (key.clone(), module_state(kind, module.default_enabled, row))
            })
            .collect();
        resolve_requirements(&own, kinds)
    }

    fn states(
        &self,
        registered: &BTreeMap<ModuleKey, RegisteredModule>,
        kinds: &BTreeMap<ModuleKey, ModuleKind>,
        org: Id<Organization>,
    ) -> BTreeMap<ModuleKey, ModuleState> {
        effective(self.resolved(registered, kinds, org))
    }
}

fn effective(resolved: BTreeMap<ModuleKey, ResolvedModule>) -> BTreeMap<ModuleKey, ModuleState> {
    resolved
        .into_iter()
        .map(|(key, module)| (key, module.effective))
        .collect()
}

impl PgModuleActivationRepository {
    pub fn new(
        pool: PgPool,
        org_reader: Arc<dyn OrganizationReader>,
        registered: BTreeMap<ModuleKey, RegisteredModule>,
    ) -> Self {
        let kinds = registered
            .iter()
            .map(|(key, module)| (key.clone(), module.kind.clone()))
            .collect();
        Self {
            pool,
            org_reader,
            registered,
            kinds,
        }
    }

    async fn snapshot(&self) -> Result<Snapshot, RepositoryError> {
        let hierarchy = self.org_reader.hierarchy().await?;
        let rows = sqlx::query!(
            r#"SELECT organization_id, module_key, released, enabled FROM organization_modules"#
        )
        .fetch_all(&self.pool)
        .await?;
        let mut by_org: HashMap<Id<Organization>, BTreeMap<ModuleKey, ModuleState>> =
            HashMap::new();
        for row in rows {
            by_org
                .entry(Id::new(row.organization_id))
                .or_default()
                .insert(
                    ModuleKey::new(&row.module_key)?,
                    ModuleState {
                        released: row.released,
                        enabled: row.enabled,
                    },
                );
        }

        Ok(Snapshot {
            hierarchy,
            rows: by_org,
        })
    }

    async fn orgs_where(
        &self,
        key: &ModuleKey,
        pred: fn(ModuleState) -> bool,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        if !self.registered.contains_key(key) {
            return Ok(BTreeSet::new());
        }
        let snapshot = self.snapshot().await?;
        let orgs = self.org_reader.all().await?;
        Ok(orgs
            .into_iter()
            .map(|org| org.id)
            .filter(|id| {
                snapshot
                    .states(&self.registered, &self.kinds, *id)
                    .get(key)
                    .is_some_and(|state| pred(*state))
            })
            .collect())
    }
}

#[async_trait]
impl ModuleActivationReader for PgModuleActivationRepository {
    #[tracing::instrument(level = "debug", skip(self))]
    async fn resolve(
        &self,
        org: Id<Organization>,
    ) -> Result<BTreeMap<ModuleKey, ModuleState>, RepositoryError> {
        let snapshot = self.snapshot().await?;
        // An unknown id would otherwise be treated as the root.
        if !snapshot.hierarchy.knows(org) {
            return Err(RepositoryError::NotFound);
        }
        Ok(snapshot.states(&self.registered, &self.kinds, org))
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn active_orgs(
        &self,
        key: &ModuleKey,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        self.orgs_where(key, ModuleState::active).await
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn released_orgs(
        &self,
        key: &ModuleKey,
    ) -> Result<BTreeSet<Id<Organization>>, RepositoryError> {
        self.orgs_where(key, |state| state.released).await
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn tenants(
        &self,
    ) -> Result<BTreeMap<Id<Organization>, BTreeMap<ModuleKey, ModuleState>>, RepositoryError> {
        let snapshot = self.snapshot().await?;
        let orgs = self.org_reader.all().await?;
        Ok(orgs
            .into_iter()
            .map(|org| org.id)
            .filter(|id| snapshot.hierarchy.tenant_of(*id) == Some(*id))
            .map(|id| (id, snapshot.states(&self.registered, &self.kinds, id)))
            .collect())
    }
}

#[async_trait]
impl ModuleActivationOverview for PgModuleActivationRepository {
    #[tracing::instrument(level = "debug", skip(self))]
    async fn resolve_detailed(
        &self,
        org: Id<Organization>,
    ) -> Result<BTreeMap<ModuleKey, ResolvedModule>, RepositoryError> {
        let snapshot = self.snapshot().await?;
        if !snapshot.hierarchy.knows(org) {
            return Err(RepositoryError::NotFound);
        }
        Ok(snapshot.resolved(&self.registered, &self.kinds, org))
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn tenants_detailed(
        &self,
    ) -> Result<BTreeMap<Id<Organization>, BTreeMap<ModuleKey, ResolvedModule>>, RepositoryError>
    {
        let snapshot = self.snapshot().await?;
        let orgs = self.org_reader.all().await?;
        Ok(orgs
            .into_iter()
            .map(|org| org.id)
            .filter(|id| snapshot.hierarchy.tenant_of(*id) == Some(*id))
            .map(|id| (id, snapshot.resolved(&self.registered, &self.kinds, id)))
            .collect())
    }
}

#[async_trait]
impl ModuleActivationWriter for PgModuleActivationRepository {
    #[tracing::instrument(level = "info", skip(self, changes))]
    async fn switch(
        &self,
        holder: Id<Organization>,
        changes: &BTreeMap<ModuleKey, bool>,
    ) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await?;
        for (key, enabled) in changes {
            sqlx::query!(
                r#"INSERT INTO organization_modules (organization_id, module_key, released, enabled)
                   VALUES ($1, $2, FALSE, $3)
                   ON CONFLICT (organization_id, module_key)
                   DO UPDATE SET enabled = EXCLUDED.enabled"#,
                holder.value(),
                key.as_str(),
                enabled
            )
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    // The first release inserts the row switched on; a later one only sets
    // `released` and keeps the tenant's switch.
    #[tracing::instrument(level = "info", skip(self, changes))]
    async fn release(
        &self,
        tenant: Id<Organization>,
        changes: &BTreeMap<ModuleKey, bool>,
    ) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await?;
        for (key, release) in changes {
            if *release {
                sqlx::query!(
                    r#"INSERT INTO organization_modules (organization_id, module_key, released, enabled)
                       VALUES ($1, $2, TRUE, TRUE)
                       ON CONFLICT (organization_id, module_key)
                       DO UPDATE SET released = TRUE"#,
                    tenant.value(),
                    key.as_str()
                )
                .execute(&mut *tx)
                .await?;
            } else {
                sqlx::query!(
                    r#"UPDATE organization_modules SET released = FALSE
                       WHERE organization_id = $1 AND module_key = $2"#,
                    tenant.value(),
                    key.as_str()
                )
                .execute(&mut *tx)
                .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}
