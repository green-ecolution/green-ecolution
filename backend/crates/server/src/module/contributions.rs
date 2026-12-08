use std::{collections::BTreeMap, sync::Arc};

use domain::{
    capacity::CapacityCatalog,
    event_bus::EventHandler,
    module::{DashboardProvider, ModuleKey, ModuleStatistics},
    planning::PlanningProvider,
    target::TargetCatalog,
};
use utoipa::openapi::OpenApi;

use super::{BackgroundTask, ModuleMount, ModuleRuntime, ModuleSetupError, check_planning_kind};
use crate::service::{module_access::ModuleAccess, sensor_parsers::SensorPayloadParser};

/// Everything the built modules hand back, collected before any registry is
/// installed, so startup fails on a bad module before it mounts anything.
pub struct ModuleContributions {
    pub(crate) capacities: Arc<CapacityCatalog>,
    pub mounts: Vec<ModuleMount>,
    pub event_handlers: Vec<Arc<dyn EventHandler>>,
    pub background_tasks: Vec<BackgroundTask>,
    pub sensor_parsers: Vec<Arc<dyn SensorPayloadParser>>,
    pub targets: BTreeMap<ModuleKey, Arc<dyn TargetCatalog>>,
    pub planning: BTreeMap<ModuleKey, Arc<dyn PlanningProvider>>,
    pub statistics: BTreeMap<ModuleKey, Arc<dyn ModuleStatistics>>,
    pub dashboard: BTreeMap<ModuleKey, (Arc<dyn DashboardProvider>, ModuleAccess)>,
}

impl ModuleContributions {
    pub fn new(capacities: Arc<CapacityCatalog>) -> Self {
        Self {
            capacities,
            mounts: Vec::new(),
            event_handlers: Vec::new(),
            background_tasks: Vec::new(),
            sensor_parsers: Vec::new(),
            targets: BTreeMap::new(),
            planning: BTreeMap::new(),
            statistics: BTreeMap::new(),
            dashboard: BTreeMap::new(),
        }
    }

    pub fn absorb(
        &mut self,
        key: &ModuleKey,
        runtime: ModuleRuntime,
        openapi: OpenApi,
        access: ModuleAccess,
    ) -> Result<(), ModuleSetupError> {
        let ModuleRuntime {
            routes,
            event_handlers,
            background_tasks,
            targets,
            planning,
            statistics,
            dashboard,
            sensor_parsers,
            provided: _,
        } = runtime;
        if let Some(provider) = &planning {
            check_planning_kind(key, provider.as_ref(), &self.capacities)?;
        }
        if let Some(provider) = dashboard {
            self.dashboard
                .insert(key.clone(), (provider, access.clone()));
        }
        self.mounts.push(ModuleMount {
            access,
            routes,
            openapi,
        });
        self.event_handlers.extend(event_handlers);
        self.background_tasks.extend(background_tasks);
        self.sensor_parsers.extend(sensor_parsers);
        if let Some(catalog) = targets {
            self.targets.insert(key.clone(), catalog);
        }
        if let Some(provider) = planning {
            self.planning.insert(key.clone(), provider);
        }
        if let Some(provider) = statistics {
            self.statistics.insert(key.clone(), provider);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use domain::{
        Id, RepositoryError,
        event_bus::EventHandlerError,
        events::DomainEvent,
        module::ModuleCount,
        organization::Organization,
        sensor::SensorId,
        sensor_model::SensorModel,
        shared::coordinates::Coordinate,
        target::{TargetError, TargetKindSpec, TargetPurpose, TargetRef},
    };
    use module_kit::{
        fakes::{AlwaysActive, FakeAuthorizer},
        sensor_parsers::{PayloadError, ReadingIngest},
    };

    use super::*;
    use crate::module::{
        ModuleRoutes,
        test_support::{PlansWith, catalog},
    };

    struct Handler;

    #[async_trait::async_trait]
    impl EventHandler for Handler {
        fn name(&self) -> &str {
            "fake"
        }
        async fn handle(&self, _: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
            unreachable!("absorb never dispatches events")
        }
    }

    struct Catalog;

    #[async_trait::async_trait]
    impl TargetCatalog for Catalog {
        fn kinds(&self) -> &'static [TargetKindSpec] {
            &[]
        }
        async fn admit(
            &self,
            _: &TargetRef,
            _: TargetPurpose,
        ) -> Result<Id<Organization>, TargetError> {
            unreachable!("absorb never admits targets")
        }
        async fn locate(
            &self,
            _: &[TargetRef],
        ) -> Result<HashMap<TargetRef, Coordinate>, RepositoryError> {
            unreachable!("absorb never locates targets")
        }
        async fn label(
            &self,
            _: &[TargetRef],
        ) -> Result<HashMap<TargetRef, String>, RepositoryError> {
            unreachable!("absorb never labels targets")
        }
    }

    struct Statistics;

    #[async_trait::async_trait]
    impl ModuleStatistics for Statistics {
        async fn counts(&self) -> Result<Vec<ModuleCount>, RepositoryError> {
            unreachable!("absorb never counts")
        }
    }

    struct Parser;

    impl SensorPayloadParser for Parser {
        fn model_name(&self) -> &'static str {
            "Fake"
        }
        fn parse(
            &self,
            _: &SensorModel,
            _: &serde_json::Value,
            _: SensorId,
        ) -> Result<ReadingIngest, PayloadError> {
            unreachable!("absorb never parses")
        }
    }

    fn alpha() -> ModuleKey {
        ModuleKey::new("alpha").unwrap()
    }

    fn access() -> ModuleAccess {
        ModuleAccess::new(
            alpha(),
            Arc::new(FakeAuthorizer::unrestricted()),
            Arc::new(AlwaysActive::new(alpha(), [])),
        )
    }

    fn planning_with(kind: &'static str) -> ModuleRuntime {
        let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
        runtime.planning = Some(Arc::new(PlansWith(kind)));
        runtime
    }

    #[test]
    fn absorb_rejects_a_planning_kind_the_module_does_not_declare() {
        let mut runtime = planning_with("gravel");
        runtime.event_handlers.push(Arc::new(Handler));
        runtime.background_tasks.push(Box::pin(async {}));
        runtime.sensor_parsers.push(Arc::new(Parser));
        runtime.targets = Some(Arc::new(Catalog));
        runtime.statistics = Some(Arc::new(Statistics));
        let mut contributions = ModuleContributions::new(Arc::new(catalog()));
        let err = contributions
            .absorb(&alpha(), runtime, OpenApi::default(), access())
            .unwrap_err();
        assert!(
            matches!(err, ModuleSetupError::UndeclaredCapacityKind { ref module, ref kind }
                if module == &alpha() && kind.as_str() == "gravel"),
            "{err}"
        );
        assert!(contributions.mounts.is_empty());
        assert!(contributions.event_handlers.is_empty());
        assert!(contributions.background_tasks.is_empty());
        assert!(contributions.sensor_parsers.is_empty());
        assert!(contributions.targets.is_empty());
        assert!(contributions.planning.is_empty());
        assert!(contributions.statistics.is_empty());
    }

    #[test]
    fn absorb_collects_every_contribution_under_the_module_key() {
        let mut runtime = planning_with("sand");
        runtime.event_handlers.push(Arc::new(Handler));
        runtime.background_tasks.push(Box::pin(async {}));
        runtime.sensor_parsers.push(Arc::new(Parser));
        runtime.targets = Some(Arc::new(Catalog));
        runtime.statistics = Some(Arc::new(Statistics));
        let mut contributions = ModuleContributions::new(Arc::new(catalog()));

        contributions
            .absorb(&alpha(), runtime, OpenApi::default(), access())
            .unwrap();

        assert_eq!(contributions.mounts.len(), 1);
        assert_eq!(contributions.mounts[0].access.key(), &alpha());
        assert_eq!(contributions.event_handlers.len(), 1);
        assert_eq!(contributions.background_tasks.len(), 1);
        assert_eq!(contributions.sensor_parsers.len(), 1);
        assert_eq!(contributions.targets.keys().collect::<Vec<_>>(), [&alpha()]);
        assert_eq!(
            contributions.planning.keys().collect::<Vec<_>>(),
            [&alpha()]
        );
        assert_eq!(
            contributions.statistics.keys().collect::<Vec<_>>(),
            [&alpha()]
        );
    }
}
