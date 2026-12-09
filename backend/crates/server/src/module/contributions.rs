use std::{collections::BTreeMap, sync::Arc};

use domain::{
    capacity::CapacityCatalog,
    event_bus::EventHandler,
    module::{DashboardProvider, ModuleKey, ModuleKind, ModuleStatistics},
    planning::PlanningProvider,
    target::TargetCatalog,
};
use module_kit::{
    lifecycle::Participant,
    list::{contributed::RegisteredFilter, contributed_sort::RegisteredSort},
    provided::ProvidedPorts,
};
use utoipa::openapi::OpenApi;

use super::{
    BackgroundTask, ModuleMount, ModuleRuntime, ModuleSetupError, check_filters, check_object_kind,
    check_participants, check_planning_kind, check_sorts,
};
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
    pub participants: Vec<Participant>,
    pub filters: Vec<RegisteredFilter>,
    pub sorts: Vec<RegisteredSort>,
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
            participants: Vec::new(),
            filters: Vec::new(),
            sorts: Vec::new(),
        }
    }

    pub fn absorb(
        &mut self,
        key: &ModuleKey,
        kind: &ModuleKind,
        runtime: ModuleRuntime,
        openapi: OpenApi,
        access: ModuleAccess,
    ) -> Result<ProvidedPorts, ModuleSetupError> {
        let ModuleRuntime {
            routes,
            event_handlers,
            background_tasks,
            targets,
            planning,
            statistics,
            dashboard,
            sensor_parsers,
            provided,
            participants,
            filters,
            sorts,
        } = runtime;
        if !provided.is_empty() && !matches!(kind, ModuleKind::Inventory) {
            return Err(ModuleSetupError::PortFromTask {
                module: key.clone(),
            });
        }
        if let Some(port) = provided.duplicate() {
            return Err(ModuleSetupError::DuplicatePort {
                module: key.clone(),
                port,
            });
        }
        if let Some(provider) = &planning {
            check_planning_kind(key, provider.as_ref(), &self.capacities)?;
        }
        check_participants(key, kind, participants.iter().map(|(object, _)| object))?;
        check_filters(
            key,
            kind,
            filters
                .iter()
                .map(|(object, filter)| (object, filter.name())),
        )?;
        check_sorts(
            key,
            kind,
            sorts.iter().map(|(object, sort)| (object, sort.name())),
        )?;
        for object in participants
            .iter()
            .map(|(object, _)| object)
            .chain(filters.iter().map(|(object, _)| object))
            .chain(sorts.iter().map(|(object, _)| object))
        {
            check_object_kind(
                key,
                object,
                self.targets.get(&object.module).map(|c| c.as_ref()),
            )?;
        }
        if let Some(provider) = dashboard {
            self.dashboard
                .insert(key.clone(), (provider, access.clone()));
        }
        self.mounts.push(ModuleMount {
            key: key.clone(),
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
        self.participants
            .extend(
                participants
                    .into_iter()
                    .map(|(object, participant)| Participant {
                        object,
                        module: key.clone(),
                        participant,
                    }),
            );
        self.filters.extend(
            filters
                .into_iter()
                .map(|(object, filter)| RegisteredFilter {
                    object,
                    module: key.clone(),
                    filter,
                }),
        );
        self.sorts
            .extend(sorts.into_iter().map(|(object, sort)| RegisteredSort {
                object,
                module: key.clone(),
                sort,
            }));
        Ok(provided)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use domain::{
        Id, RepositoryError,
        authorization::ResourceKey,
        event_bus::EventHandlerError,
        events::DomainEvent,
        module::ModuleCount,
        organization::Organization,
        sensor::SensorId,
        sensor_model::SensorModel,
        shared::coordinates::Coordinate,
        target::{TargetError, TargetKind, TargetKindSpec, TargetPurpose, TargetRef},
    };
    use module_kit::{
        error::ServiceError,
        fakes::{AlwaysActive, FakeAuthorizer},
        lifecycle::{
            NothingToFinish, ObjectChange, ObjectKindRef, ObjectParticipant, Participation,
            PreparedChange,
        },
        list::{
            contributed::{ObjectFilter, ObjectSubquery},
            contributed_sort::{ObjectSort, ObjectSortSubquery},
        },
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

    struct Catalog(&'static [TargetKindSpec]);

    const ITEMS: [TargetKindSpec; 1] = [TargetKindSpec {
        kind: "item",
        accepts_sensors: false,
        commentable: false,
        resource: ResourceKey::declare("stock_item"),
    }];

    #[async_trait::async_trait]
    impl TargetCatalog for Catalog {
        fn kinds(&self) -> &'static [TargetKindSpec] {
            self.0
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

    struct Participant;

    #[async_trait::async_trait]
    impl ObjectParticipant for Participant {
        async fn prepare(
            &self,
            _: &TargetRef,
            _: &ObjectChange,
            _: Participation,
        ) -> Result<Box<dyn PreparedChange>, ServiceError> {
            Ok(Box::new(NothingToFinish))
        }
    }

    struct Status;

    #[async_trait::async_trait]
    impl ObjectFilter for Status {
        fn name(&self) -> &'static str {
            "status"
        }
        async fn subquery(
            &self,
            _: &[String],
            _: &[Id<Organization>],
        ) -> Result<ObjectSubquery, ServiceError> {
            unreachable!("absorb never resolves filters")
        }
    }

    struct Due;

    #[async_trait::async_trait]
    impl ObjectSort for Due {
        fn name(&self) -> &'static str {
            "due"
        }
        async fn subquery(
            &self,
            _: &[Id<Organization>],
        ) -> Result<ObjectSortSubquery, ServiceError> {
            unreachable!("absorb never resolves sorts")
        }
    }

    fn items_of(module: &str) -> ObjectKindRef {
        kind_of(module, "item")
    }

    fn kind_of(module: &str, kind: &str) -> ObjectKindRef {
        ObjectKindRef {
            module: ModuleKey::new(module).unwrap(),
            kind: TargetKind::new(kind).unwrap(),
        }
    }

    fn stock() -> ModuleKey {
        ModuleKey::new("stock").unwrap()
    }

    fn on_stock() -> ModuleKind {
        ModuleKind::Task {
            builds_on: Some(ModuleKey::new("stock").unwrap()),
        }
    }

    fn alpha() -> ModuleKey {
        ModuleKey::new("alpha").unwrap()
    }

    fn access() -> ModuleAccess {
        access_of(alpha())
    }

    fn access_of(key: ModuleKey) -> ModuleAccess {
        ModuleAccess::new(
            key.clone(),
            Arc::new(FakeAuthorizer::unrestricted()),
            Arc::new(AlwaysActive::new(key, [])),
        )
    }

    /// Contributions that already hold the inventory `stock`, with `catalog`.
    fn after_stock(items: Option<Arc<dyn TargetCatalog>>) -> ModuleContributions {
        let mut contributions = ModuleContributions::new(Arc::new(catalog()));
        let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
        runtime.targets = items;
        contributions
            .absorb(
                &stock(),
                &ModuleKind::Inventory,
                runtime,
                OpenApi::default(),
                access_of(stock()),
            )
            .unwrap();
        contributions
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
        runtime.targets = Some(Arc::new(Catalog(&[])));
        runtime.statistics = Some(Arc::new(Statistics));
        runtime
            .participants
            .push((items_of("stock"), Arc::new(Participant)));
        let mut contributions = ModuleContributions::new(Arc::new(catalog()));
        let err = contributions
            .absorb(&alpha(), &on_stock(), runtime, OpenApi::default(), access())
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
        assert!(contributions.participants.is_empty());
    }

    #[test]
    fn absorb_rejects_a_participant_outside_the_inventory() {
        let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
        runtime
            .participants
            .push((items_of("other"), Arc::new(Participant)));
        let mut contributions = ModuleContributions::new(Arc::new(catalog()));

        let err = contributions
            .absorb(&alpha(), &on_stock(), runtime, OpenApi::default(), access())
            .unwrap_err();

        assert!(
            matches!(err, ModuleSetupError::ParticipantOutsideInventory { ref module, ref object }
                if module == &alpha() && object == &items_of("other")),
            "{err}"
        );
        assert!(contributions.mounts.is_empty());
        assert!(contributions.participants.is_empty());
    }

    #[test]
    fn absorb_rejects_a_filter_outside_the_inventory_or_twice_on_one_kind() {
        let cases = [
            (vec![items_of("other")], true),
            (vec![items_of("stock"), items_of("stock")], false),
        ];
        for (filters, outside) in cases {
            let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
            runtime
                .participants
                .push((items_of("stock"), Arc::new(Participant)));
            runtime.filters = filters
                .into_iter()
                .map(|object| (object, Arc::new(Status) as Arc<dyn ObjectFilter>))
                .collect();
            let mut contributions = ModuleContributions::new(Arc::new(catalog()));

            let err = contributions
                .absorb(&alpha(), &on_stock(), runtime, OpenApi::default(), access())
                .unwrap_err();

            if outside {
                assert!(
                    matches!(err, ModuleSetupError::FilterOutsideInventory { .. }),
                    "{err}"
                );
            } else {
                assert!(
                    matches!(err, ModuleSetupError::DuplicateFilter { .. }),
                    "{err}"
                );
            }
            assert!(contributions.mounts.is_empty());
            assert!(contributions.participants.is_empty());
            assert!(contributions.filters.is_empty());
        }
    }

    #[test]
    fn absorb_rejects_a_participant_or_filter_on_a_kind_the_inventory_does_not_declare() {
        let declared: Option<Arc<dyn TargetCatalog>> = Some(Arc::new(Catalog(&ITEMS)));
        let shelf = kind_of("stock", "shelf");
        let cases = [
            (declared.clone(), Some(shelf.clone()), None),
            (declared, None, Some(shelf.clone())),
            (None, Some(items_of("stock")), None),
            (None, None, Some(items_of("stock"))),
        ];
        for (inventory, participant, filter) in cases {
            let refused = participant.clone().or(filter.clone()).unwrap();
            let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
            if let Some(object) = participant {
                runtime.participants.push((object, Arc::new(Participant)));
            }
            if let Some(object) = filter {
                runtime.filters.push((object, Arc::new(Status)));
            }
            let mut contributions = after_stock(inventory);

            let err = contributions
                .absorb(&alpha(), &on_stock(), runtime, OpenApi::default(), access())
                .unwrap_err();

            assert!(
                matches!(err, ModuleSetupError::UnknownObjectKind { ref module, ref object }
                    if module == &alpha() && object == &refused),
                "{err}"
            );
            assert_eq!(contributions.mounts.len(), 1);
            assert!(contributions.participants.is_empty());
            assert!(contributions.filters.is_empty());
        }
    }

    trait Port: Send + Sync {}
    impl Port for Participant {}

    #[test]
    fn absorb_rejects_a_port_from_a_task() {
        let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
        runtime.provide::<dyn Port>(Arc::new(Participant));
        let mut contributions = ModuleContributions::new(Arc::new(catalog()));

        let err = contributions
            .absorb(&alpha(), &on_stock(), runtime, OpenApi::default(), access())
            .unwrap_err();

        assert!(
            matches!(err, ModuleSetupError::PortFromTask { ref module } if module == &alpha()),
            "{err}"
        );
        assert!(contributions.mounts.is_empty());
    }

    #[test]
    fn absorb_rejects_a_port_provided_twice() {
        let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
        runtime.provide::<dyn Port>(Arc::new(Participant));
        runtime.provide_for::<dyn Port>(|_| Arc::new(Participant));
        let mut contributions = ModuleContributions::new(Arc::new(catalog()));

        let err = contributions
            .absorb(
                &stock(),
                &ModuleKind::Inventory,
                runtime,
                OpenApi::default(),
                access_of(stock()),
            )
            .unwrap_err();

        assert!(
            matches!(err, ModuleSetupError::DuplicatePort { ref module, port }
                if module == &stock() && port.contains("Port")),
            "{err}"
        );
        assert!(contributions.mounts.is_empty());
    }

    #[test]
    fn absorb_hands_back_an_inventory_s_ports() {
        let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
        runtime.provide::<dyn Port>(Arc::new(Participant));
        let mut contributions = ModuleContributions::new(Arc::new(catalog()));

        let ports = contributions
            .absorb(
                &stock(),
                &ModuleKind::Inventory,
                runtime,
                OpenApi::default(),
                access_of(stock()),
            )
            .unwrap();

        assert!(ports.get::<dyn Port>().is_some());
    }

    #[test]
    fn absorb_collects_every_contribution_under_the_module_key() {
        let mut runtime = planning_with("sand");
        runtime.event_handlers.push(Arc::new(Handler));
        runtime.background_tasks.push(Box::pin(async {}));
        runtime.sensor_parsers.push(Arc::new(Parser));
        runtime.targets = Some(Arc::new(Catalog(&[])));
        runtime.statistics = Some(Arc::new(Statistics));
        runtime
            .participants
            .push((items_of("stock"), Arc::new(Participant)));
        runtime.filters.push((items_of("stock"), Arc::new(Status)));
        runtime.sorts.push((items_of("stock"), Arc::new(Due)));
        let mut contributions = after_stock(Some(Arc::new(Catalog(&ITEMS))));

        contributions
            .absorb(&alpha(), &on_stock(), runtime, OpenApi::default(), access())
            .unwrap();

        assert_eq!(contributions.mounts.len(), 2);
        assert_eq!(contributions.mounts[1].access.key(), &alpha());
        assert_eq!(contributions.event_handlers.len(), 1);
        assert_eq!(contributions.background_tasks.len(), 1);
        assert_eq!(contributions.sensor_parsers.len(), 1);
        assert_eq!(
            contributions.targets.keys().collect::<Vec<_>>(),
            [&alpha(), &stock()]
        );
        assert_eq!(
            contributions.planning.keys().collect::<Vec<_>>(),
            [&alpha()]
        );
        assert_eq!(
            contributions.statistics.keys().collect::<Vec<_>>(),
            [&alpha()]
        );
        assert_eq!(contributions.participants.len(), 1);
        assert_eq!(contributions.participants[0].module, alpha());
        assert_eq!(contributions.participants[0].object, items_of("stock"));
        assert_eq!(contributions.filters.len(), 1);
        assert_eq!(contributions.filters[0].module, alpha());
        assert_eq!(contributions.filters[0].object, items_of("stock"));
        assert_eq!(contributions.filters[0].filter.name(), "status");
        assert_eq!(contributions.sorts.len(), 1);
        assert_eq!(contributions.sorts[0].module, alpha());
        assert_eq!(contributions.sorts[0].object, items_of("stock"));
        assert_eq!(contributions.sorts[0].sort.name(), "due");
    }

    #[test]
    fn absorb_rejects_a_sort_outside_the_inventory_twice_or_on_an_undeclared_kind() {
        let shelf = kind_of("stock", "shelf");
        let cases = [
            (vec![items_of("other")], "outside"),
            (vec![items_of("stock"), items_of("stock")], "twice"),
            (vec![shelf.clone()], "undeclared"),
        ];
        for (sorts, case) in cases {
            let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
            runtime.sorts = sorts
                .into_iter()
                .map(|object| (object, Arc::new(Due) as Arc<dyn ObjectSort>))
                .collect();
            let mut contributions = after_stock(Some(Arc::new(Catalog(&ITEMS))));

            let err = contributions
                .absorb(&alpha(), &on_stock(), runtime, OpenApi::default(), access())
                .unwrap_err();

            let expected = match case {
                "outside" => matches!(err, ModuleSetupError::SortOutsideInventory { .. }),
                "twice" => matches!(err, ModuleSetupError::DuplicateSort { .. }),
                _ => {
                    matches!(err, ModuleSetupError::UnknownObjectKind { ref object, .. } if object == &shelf)
                }
            };
            assert!(expected, "{case}: {err}");
            assert_eq!(contributions.mounts.len(), 1);
            assert!(contributions.sorts.is_empty());
        }
    }
}
