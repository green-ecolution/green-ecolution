use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

use domain::{
    authorization::{Action, Caller, Permission, Visibility},
    module::{AttentionItem, DashboardFigure, DashboardProvider, ModuleKey, ObjectTotal},
};

use crate::service::{module_access::ModuleAccess, targets::RegistryAlreadyInstalled};

type Providers = BTreeMap<ModuleKey, (Arc<dyn DashboardProvider>, ModuleAccess)>;

/// Filled once after the modules are built, like [`super::statistics_registry::StatisticsRegistry`].
#[derive(Default)]
pub struct DashboardRegistry {
    providers: OnceLock<Providers>,
}

/// The module parts of the start page; `attention` is not ranked yet.
#[derive(Debug, Default)]
pub struct ModuleDashboard {
    pub figures: Vec<(ModuleKey, DashboardFigure)>,
    pub attention: Vec<(ModuleKey, AttentionItem)>,
    pub totals: Vec<(ModuleKey, ObjectTotal)>,
}

impl DashboardRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn install(&self, providers: Providers) -> Result<(), RegistryAlreadyInstalled> {
        self.providers
            .set(providers)
            .map_err(|_| RegistryAlreadyInstalled)
    }

    /// A module the caller may not read, or that is active nowhere they see,
    /// is left out; so is a module whose provider fails.
    pub async fn collect(&self, caller: Caller, limit: usize) -> ModuleDashboard {
        let mut out = ModuleDashboard::default();
        for (key, (provider, access)) in self.providers.get().into_iter().flatten() {
            let permission = Permission::new(provider.resource(), Action::Read);
            let visible = match access.visible_orgs(caller, permission).await {
                Ok(Visibility::Only(orgs)) if orgs.is_empty() => continue,
                Ok(visible) => visible,
                Err(e) => {
                    tracing::warn!(module = %key, error = %e, "dashboard visibility failed");
                    continue;
                }
            };
            let part = async {
                Ok::<_, domain::RepositoryError>((
                    provider.figures(&visible).await?,
                    provider.attention(&visible, limit).await?,
                    provider.totals(&visible).await?,
                ))
            };
            match part.await {
                Ok((figures, attention, totals)) => {
                    out.figures
                        .extend(figures.into_iter().map(|f| (key.clone(), f)));
                    out.attention
                        .extend(attention.into_iter().map(|a| (key.clone(), a)));
                    out.totals
                        .extend(totals.into_iter().map(|t| (key.clone(), t)));
                }
                Err(e) => tracing::warn!(module = %key, error = %e, "dashboard provider failed"),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use domain::{
        Id, RepositoryError,
        authorization::{AccessContext, ResourceKey},
        module::Severity,
        target::TargetRef,
    };
    use module_kit::fakes::{AlwaysActive, FakeAuthorizer};
    use uuid::Uuid;

    use super::*;

    const THING: ResourceKey = ResourceKey::declare("thing");

    struct Fake {
        fail: bool,
    }

    #[async_trait::async_trait]
    impl DashboardProvider for Fake {
        fn resource(&self) -> ResourceKey {
            THING
        }

        async fn figures(&self, _: &Visibility) -> Result<Vec<DashboardFigure>, RepositoryError> {
            if self.fail {
                return Err(RepositoryError::Internal("boom".into()));
            }
            Ok(vec![DashboardFigure {
                kind: "broken",
                count: 2,
                severity: Some(Severity::Critical),
            }])
        }

        async fn attention(
            &self,
            _: &Visibility,
            _: usize,
        ) -> Result<Vec<AttentionItem>, RepositoryError> {
            Ok(vec![AttentionItem {
                target: TargetRef::new("alpha", "thing", Uuid::now_v7()).unwrap(),
                label: "A".into(),
                organization_id: Id::new_v7(),
                severity: Severity::Warning,
                weight: 0.5,
                reason_code: "test",
                reason_values: BTreeMap::new(),
            }])
        }

        async fn totals(&self, _: &Visibility) -> Result<Vec<ObjectTotal>, RepositoryError> {
            Ok(vec![ObjectTotal {
                kind: "thing",
                count: 4,
            }])
        }
    }

    type Entry = (ModuleKey, (Arc<dyn DashboardProvider>, ModuleAccess));

    fn key(name: &str) -> ModuleKey {
        ModuleKey::new(name).unwrap()
    }

    fn entry(
        name: &str,
        fail: bool,
        orgs: BTreeSet<Id<domain::organization::Organization>>,
    ) -> Entry {
        let access = ModuleAccess::new(
            key(name),
            Arc::new(FakeAuthorizer::with(AccessContext::unrestricted())),
            Arc::new(AlwaysActive::new(key(name), orgs)),
        );
        (key(name), (Arc::new(Fake { fail }), access))
    }

    fn registry(entries: Vec<Entry>) -> DashboardRegistry {
        let registry = DashboardRegistry::new();
        registry.install(entries.into_iter().collect()).unwrap();
        registry
    }

    fn caller() -> Caller {
        Caller::unscoped(Uuid::now_v7())
    }

    #[tokio::test]
    async fn collect_skips_a_module_without_read_right() {
        let registry = registry(vec![entry("alpha", false, BTreeSet::new())]);
        let out = registry.collect(caller(), 6).await;
        assert!(out.figures.is_empty());
        assert!(out.attention.is_empty());
        assert!(out.totals.is_empty());
    }

    #[tokio::test]
    async fn collect_leaves_out_a_failing_provider() {
        let org = Id::new_v7();
        let registry = registry(vec![
            entry("alpha", true, BTreeSet::from([org])),
            entry("beta", false, BTreeSet::from([org])),
        ]);
        let out = registry.collect(caller(), 6).await;
        assert_eq!(out.figures.len(), 1);
        assert_eq!(out.figures[0].0, key("beta"));
        assert_eq!(out.attention.len(), 1);
        assert_eq!(out.totals.len(), 1);
    }
}
