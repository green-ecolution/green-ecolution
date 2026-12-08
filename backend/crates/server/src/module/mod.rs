//! The host side of feature modules: the startup checks, the collection of
//! what the modules hand back and what the HTTP layer mounts. The contract
//! itself lives in `module_kit::module`.

use std::collections::{BTreeMap, BTreeSet};

use domain::{
    capacity::{CapacityCatalog, CapacityKind},
    module::{ModuleKey, ModuleKind},
    planning::PlanningProvider,
    target::TargetCatalog,
};
use module_kit::lifecycle::ObjectKindRef;

pub(crate) use module_kit::module::{
    BackgroundTask, Module, ModuleContext, ModuleRoutes, ModuleRuntime,
};

use crate::service::module_access::ModuleAccess;

pub mod contributions;
mod ports;

/// Indices into `modules` with inventories first; both groups keep their order.
pub fn build_order(modules: &[Box<dyn Module>]) -> Vec<usize> {
    let (inventories, tasks): (Vec<usize>, Vec<usize>) =
        (0..modules.len()).partition(|&i| matches!(modules[i].kind(), ModuleKind::Inventory));
    inventories.into_iter().chain(tasks).collect()
}

/// What the HTTP layer mounts for one module. The routers carry the module's
/// paths but not its tag descriptions, which only `Module::openapi` has.
pub struct ModuleMount {
    /// Guards the module's protected routes.
    pub access: ModuleAccess,
    pub routes: ModuleRoutes,
    pub openapi: utoipa::openapi::OpenApi,
}

#[derive(Debug, thiserror::Error)]
pub enum ModuleSetupError {
    #[error("module {0} is registered twice")]
    DuplicateKey(ModuleKey),
    #[error("route {path} of module {module} collides with {existing}, served by {owner}")]
    RouteCollision {
        path: String,
        module: ModuleKey,
        existing: String,
        owner: String,
    },
    #[error("module {module} builds on {builds_on}, which is not registered")]
    UnknownInventory {
        module: ModuleKey,
        builds_on: ModuleKey,
    },
    #[error("module {module} builds on {builds_on}, which is not an inventory module")]
    BuildsOnTask {
        module: ModuleKey,
        builds_on: ModuleKey,
    },
    #[error("module {module} plans with capacity kind {kind} but does not declare it")]
    UndeclaredCapacityKind {
        module: ModuleKey,
        kind: CapacityKind,
    },
    #[error(
        "module {module} takes part in {object}, which is no object of the inventory it builds on"
    )]
    ParticipantOutsideInventory {
        module: ModuleKey,
        object: ObjectKindRef,
    },
    #[error(
        "module {module} registers a filter on {object}, which is no object of the inventory it builds on"
    )]
    FilterOutsideInventory {
        module: ModuleKey,
        object: ObjectKindRef,
    },
    #[error(
        "module {module} registers a sort on {object}, which is no object of the inventory it builds on"
    )]
    SortOutsideInventory {
        module: ModuleKey,
        object: ObjectKindRef,
    },
    #[error(
        "module {module} takes part in, filters or sorts {object}, a kind the inventory does not declare"
    )]
    UnknownObjectKind {
        module: ModuleKey,
        object: ObjectKindRef,
    },
    #[error("module {module} provides ports but is no inventory, so no module could fetch them")]
    PortFromTask { module: ModuleKey },
    #[error("module {module} provides the port {port} twice")]
    DuplicatePort {
        module: ModuleKey,
        port: &'static str,
    },
    #[error("module {module} registers the filter {name} on {object} twice")]
    DuplicateFilter {
        module: ModuleKey,
        object: ObjectKindRef,
        name: String,
    },
    #[error("module {module} registers the sort {name} on {object} twice")]
    DuplicateSort {
        module: ModuleKey,
        object: ObjectKindRef,
        name: String,
    },
}

enum NamedContributionError<'a> {
    OutsideInventory(&'a ObjectKindRef),
    Duplicate(&'a ObjectKindRef, &'a str),
}

/// Like participants, a task contributes only to the objects of the
/// inventory it builds on, and a name is unique per object kind since it is
/// the wire key.
fn check_named<'a>(
    kind: &ModuleKind,
    contributions: impl IntoIterator<Item = (&'a ObjectKindRef, &'a str)>,
) -> Result<(), NamedContributionError<'a>> {
    let mut seen = BTreeSet::new();
    for (object, name) in contributions {
        if kind.builds_on() != Some(&object.module) {
            return Err(NamedContributionError::OutsideInventory(object));
        }
        if !seen.insert((object, name)) {
            return Err(NamedContributionError::Duplicate(object, name));
        }
    }
    Ok(())
}

pub fn check_filters<'a>(
    module: &ModuleKey,
    kind: &ModuleKind,
    filters: impl IntoIterator<Item = (&'a ObjectKindRef, &'a str)>,
) -> Result<(), ModuleSetupError> {
    check_named(kind, filters).map_err(|err| match err {
        NamedContributionError::OutsideInventory(object) => {
            ModuleSetupError::FilterOutsideInventory {
                module: module.clone(),
                object: object.clone(),
            }
        }
        NamedContributionError::Duplicate(object, name) => ModuleSetupError::DuplicateFilter {
            module: module.clone(),
            object: object.clone(),
            name: name.to_owned(),
        },
    })
}

/// The same rules as `check_filters`; sorts and filters name apart, since
/// they travel in different query parameters.
pub fn check_sorts<'a>(
    module: &ModuleKey,
    kind: &ModuleKind,
    sorts: impl IntoIterator<Item = (&'a ObjectKindRef, &'a str)>,
) -> Result<(), ModuleSetupError> {
    check_named(kind, sorts).map_err(|err| match err {
        NamedContributionError::OutsideInventory(object) => {
            ModuleSetupError::SortOutsideInventory {
                module: module.clone(),
                object: object.clone(),
            }
        }
        NamedContributionError::Duplicate(object, name) => ModuleSetupError::DuplicateSort {
            module: module.clone(),
            object: object.clone(),
            name: name.to_owned(),
        },
    })
}

/// A task takes part only in the objects of the inventory it builds on.
pub fn check_participants<'a>(
    module: &ModuleKey,
    kind: &ModuleKind,
    objects: impl IntoIterator<Item = &'a ObjectKindRef>,
) -> Result<(), ModuleSetupError> {
    match objects
        .into_iter()
        .find(|object| kind.builds_on() != Some(&object.module))
    {
        Some(object) => Err(ModuleSetupError::ParticipantOutsideInventory {
            module: module.clone(),
            object: object.clone(),
        }),
        None => Ok(()),
    }
}

/// A participant, filter or sort on a kind the inventory's catalog does not list
/// would never match an object, so a veto would be lost without a word.
pub fn check_object_kind(
    module: &ModuleKey,
    object: &ObjectKindRef,
    inventory: Option<&dyn TargetCatalog>,
) -> Result<(), ModuleSetupError> {
    let declared = inventory.is_some_and(|catalog| {
        catalog
            .kinds()
            .iter()
            .any(|spec| spec.kind == object.kind.as_str())
    });
    if declared {
        Ok(())
    } else {
        Err(ModuleSetupError::UnknownObjectKind {
            module: module.clone(),
            object: object.clone(),
        })
    }
}

/// A module may plan only with a capacity kind it declares itself, so the
/// kind's rules (unit, unloading) come from the same module.
pub fn check_planning_kind(
    module: &ModuleKey,
    provider: &dyn PlanningProvider,
    catalog: &CapacityCatalog,
) -> Result<(), ModuleSetupError> {
    let kind = provider.capacity_kind();
    if catalog.owner(&kind) == Some(module) {
        Ok(())
    } else {
        Err(ModuleSetupError::UndeclaredCapacityKind {
            module: module.clone(),
            kind,
        })
    }
}

/// Fails before anything is mounted. axum would only panic on a few exact
/// overlaps; this names the module that caused the clash.
pub fn check_modules(
    core: &utoipa::openapi::OpenApi,
    modules: &[Box<dyn Module>],
) -> Result<(), ModuleSetupError> {
    let mut owners: BTreeMap<String, (String, String)> = core
        .paths
        .paths
        .keys()
        .map(|path| (route_shape(path), (path.clone(), "the core".to_string())))
        .collect();
    let mut keys = BTreeSet::new();
    for module in modules {
        let key = module.key();
        if !keys.insert(key.clone()) {
            return Err(ModuleSetupError::DuplicateKey(key));
        }
        for path in module.openapi().paths.paths.keys() {
            let shape = route_shape(path);
            if let Some((existing, owner)) = owners.get(&shape) {
                return Err(ModuleSetupError::RouteCollision {
                    path: path.clone(),
                    module: key,
                    existing: existing.clone(),
                    owner: owner.clone(),
                });
            }
            owners.insert(shape, (path.clone(), format!("module {key}")));
        }
    }
    let kinds: BTreeMap<ModuleKey, ModuleKind> =
        modules.iter().map(|m| (m.key(), m.kind())).collect();
    for (module, kind) in &kinds {
        let Some(builds_on) = kind.builds_on() else {
            continue;
        };
        match kinds.get(builds_on) {
            None => {
                return Err(ModuleSetupError::UnknownInventory {
                    module: module.clone(),
                    builds_on: builds_on.clone(),
                });
            }
            Some(ModuleKind::Task { .. }) => {
                return Err(ModuleSetupError::BuildsOnTask {
                    module: module.clone(),
                    builds_on: builds_on.clone(),
                });
            }
            Some(ModuleKind::Inventory) => {}
        }
    }
    Ok(())
}

/// The router treats `/x/{id}` and `/x/{other}` as the same route and panics
/// when both are mounted, so parameter names must not decide a collision.
fn route_shape(path: &str) -> String {
    let mut shape = String::with_capacity(path.len());
    let mut chars = path.chars();
    while let Some(c) = chars.next() {
        if c != '{' {
            shape.push(c);
            continue;
        }
        let name: String = chars.by_ref().take_while(|&c| c != '}').collect();
        shape.push_str(if name.starts_with('*') { "{*}" } else { "{}" });
    }
    shape
}

#[cfg(test)]
pub(crate) mod test_support {
    use domain::{
        authorization::ResourceKey,
        capacity::{CapacityCatalog, CapacityKind, CapacityKindSpec},
        module::ModuleKey,
        planning::PlanningProvider,
    };

    pub(crate) struct PlansWith(pub(crate) &'static str);

    #[async_trait::async_trait]
    impl PlanningProvider for PlansWith {
        fn capacity_kind(&self) -> CapacityKind {
            CapacityKind::new(self.0).unwrap()
        }
        fn plan_resource(&self) -> ResourceKey {
            ResourceKey::declare("fake_plan")
        }
        async fn resolve_stops(
            &self,
            _stops: &[domain::planning::StopRef],
            _org: domain::Id<domain::organization::Organization>,
        ) -> Result<Vec<domain::planning::ResolvedStop>, domain::planning::PlanningError> {
            unreachable!("startup checks never resolve stops")
        }
    }

    pub(crate) fn catalog() -> CapacityCatalog {
        CapacityCatalog::new([(
            ModuleKey::new("alpha").unwrap(),
            CapacityKindSpec {
                kind: CapacityKind::new("sand").unwrap(),
                unit: "t",
                returns_replenished: false,
            },
        )])
        .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::module::ModuleKind;
    use module_kit::module::ModuleBuildError;
    use test_support::{PlansWith, catalog};
    use utoipa_axum::{router::OpenApiRouter, routes};

    #[utoipa::path(get, path = "/organizations")]
    async fn shadows_core() {}

    #[utoipa::path(get, path = "/organizations/{id}/modules")]
    async fn shadows_core_under_another_name() {}

    #[utoipa::path(get, path = "/fake-things")]
    async fn fake_things() {}

    #[utoipa::path(get, path = "/fake-things/{id}")]
    async fn fake_thing() {}

    #[utoipa::path(get, path = "/fake-things/{thing_id}/parts")]
    async fn fake_thing_parts() {}

    struct Fake {
        key: &'static str,
        api: fn() -> utoipa::openapi::OpenApi,
        kind: ModuleKind,
    }

    impl Module for Fake {
        fn key(&self) -> ModuleKey {
            ModuleKey::new(self.key).unwrap()
        }
        fn kind(&self) -> ModuleKind {
            self.kind.clone()
        }
        fn default_enabled(&self) -> bool {
            false
        }
        fn openapi(&self) -> utoipa::openapi::OpenApi {
            (self.api)()
        }
        fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
            unreachable!("startup checks never build a module")
        }
    }

    fn task() -> ModuleKind {
        ModuleKind::Task { builds_on: None }
    }

    fn task_on(key: &str) -> ModuleKind {
        ModuleKind::Task {
            builds_on: Some(ModuleKey::new(key).unwrap()),
        }
    }

    fn module(key: &'static str, kind: ModuleKind) -> Box<dyn Module> {
        Box::new(Fake {
            key,
            api: noroutes,
            kind,
        })
    }

    fn noroutes() -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new().into_openapi()
    }

    #[test]
    fn build_order_puts_inventories_first_and_keeps_order() {
        let modules = vec![
            module("a", task()),
            module("b", ModuleKind::Inventory),
            module("c", task()),
            module("d", ModuleKind::Inventory),
        ];

        assert_eq!(build_order(&modules), vec![1, 3, 0, 2]);
    }

    #[test]
    fn a_task_on_an_unregistered_inventory_is_rejected() {
        let modules = vec![module("alpha", task_on("stock"))];
        let err = check_modules(&core(), &modules).unwrap_err();
        assert!(
            matches!(err, ModuleSetupError::UnknownInventory { .. }),
            "{err}"
        );
    }

    #[test]
    fn a_task_on_a_task_is_rejected() {
        let modules = vec![module("beta", task()), module("alpha", task_on("beta"))];
        let err = check_modules(&core(), &modules).unwrap_err();
        assert!(
            matches!(err, ModuleSetupError::BuildsOnTask { .. }),
            "{err}"
        );
    }

    #[test]
    fn a_task_on_itself_is_rejected() {
        let modules = vec![module("alpha", task_on("alpha"))];
        let err = check_modules(&core(), &modules).unwrap_err();
        assert!(
            matches!(err, ModuleSetupError::BuildsOnTask { .. }),
            "{err}"
        );
    }

    #[test]
    fn a_task_on_a_registered_inventory_passes() {
        let modules = vec![
            module("stock", ModuleKind::Inventory),
            module("alpha", task_on("stock")),
        ];
        assert!(check_modules(&core(), &modules).is_ok());
    }

    #[test]
    fn a_task_without_inventory_passes() {
        let modules = vec![module("alpha", task())];
        assert!(check_modules(&core(), &modules).is_ok());
    }

    fn things() -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new()
            .routes(routes!(fake_things))
            .into_openapi()
    }

    fn shadow() -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new()
            .routes(routes!(shadows_core))
            .into_openapi()
    }

    fn renamed_shadow() -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new()
            .routes(routes!(shadows_core_under_another_name))
            .into_openapi()
    }

    fn thing() -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new()
            .routes(routes!(fake_thing))
            .into_openapi()
    }

    fn thing_parts() -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new()
            .routes(routes!(fake_thing_parts))
            .into_openapi()
    }

    fn core() -> utoipa::openapi::OpenApi {
        crate::http::v1::core_openapi()
    }

    #[test]
    fn a_core_route_under_another_parameter_name_is_rejected() {
        let modules: Vec<Box<dyn Module>> = vec![Box::new(Fake {
            key: "alpha",
            api: renamed_shadow,
            kind: task(),
        })];
        let err = check_modules(&core(), &modules).unwrap_err();
        assert!(matches!(
            err,
            ModuleSetupError::RouteCollision { ref path, ref existing, ref owner, .. }
                if path == "/organizations/{id}/modules"
                    && existing == "/organizations/{org_id}/modules"
                    && owner == "the core"
        ));
    }

    #[test]
    fn differently_named_parameters_on_distinct_routes_pass() {
        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(Fake {
                key: "alpha",
                api: thing,
                kind: task(),
            }),
            Box::new(Fake {
                key: "beta",
                api: thing_parts,
                kind: task(),
            }),
        ];
        assert!(check_modules(&core(), &modules).is_ok());
    }

    fn object(module: &str) -> ObjectKindRef {
        ObjectKindRef {
            module: ModuleKey::new(module).unwrap(),
            kind: domain::target::TargetKind::new("item").unwrap(),
        }
    }

    #[test]
    fn a_participant_for_a_foreign_inventory_stops_the_start() {
        let alpha = ModuleKey::new("alpha").unwrap();
        let cases = [
            (task_on("stock"), "other"),
            (task(), "stock"),
            (ModuleKind::Inventory, "stock"),
        ];
        for (kind, refused) in cases {
            let err =
                check_participants(&alpha, &kind, &[object("stock"), object("other")]).unwrap_err();
            assert!(
                matches!(err, ModuleSetupError::ParticipantOutsideInventory { ref module, ref object }
                    if module == &alpha && object.module.as_str() == refused),
                "{err}"
            );
        }
    }

    #[test]
    fn a_participant_for_its_own_inventory_passes() {
        let alpha = ModuleKey::new("alpha").unwrap();
        assert!(check_participants(&alpha, &task_on("stock"), &[object("stock")]).is_ok());
    }

    fn shelf() -> ObjectKindRef {
        ObjectKindRef {
            module: ModuleKey::new("stock").unwrap(),
            kind: domain::target::TargetKind::new("shelf").unwrap(),
        }
    }

    #[test]
    fn a_filter_for_a_foreign_inventory_stops_the_start() {
        let alpha = ModuleKey::new("alpha").unwrap();
        let cases = [
            (task_on("stock"), "other"),
            (task(), "stock"),
            (ModuleKind::Inventory, "stock"),
        ];
        for (kind, refused) in cases {
            let (stock, other) = (object("stock"), object("other"));
            let err =
                check_filters(&alpha, &kind, [(&stock, "status"), (&other, "status")]).unwrap_err();
            assert!(
                matches!(err, ModuleSetupError::FilterOutsideInventory { ref module, ref object }
                    if module == &alpha && object.module.as_str() == refused),
                "{err}"
            );
        }
    }

    #[test]
    fn two_filters_with_one_name_on_one_kind_stop_the_start() {
        let alpha = ModuleKey::new("alpha").unwrap();
        let item = object("stock");

        let err = check_filters(
            &alpha,
            &task_on("stock"),
            [(&item, "status"), (&item, "due"), (&item, "status")],
        )
        .unwrap_err();

        assert!(
            matches!(err, ModuleSetupError::DuplicateFilter { ref module, ref object, ref name }
                if module == &alpha && object == &item && name == "status"),
            "{err}"
        );
    }

    #[test]
    fn one_name_on_two_kinds_of_its_own_inventory_passes() {
        let alpha = ModuleKey::new("alpha").unwrap();
        let (item, shelf) = (object("stock"), shelf());
        assert!(
            check_filters(
                &alpha,
                &task_on("stock"),
                [(&item, "status"), (&shelf, "status"), (&item, "due")]
            )
            .is_ok()
        );
    }

    #[test]
    fn a_sort_for_a_foreign_inventory_or_twice_on_one_kind_stops_the_start() {
        let alpha = ModuleKey::new("alpha").unwrap();
        let (item, other) = (object("stock"), object("other"));

        let outside = check_sorts(&alpha, &task_on("stock"), [(&other, "due")]).unwrap_err();
        let twice =
            check_sorts(&alpha, &task_on("stock"), [(&item, "due"), (&item, "due")]).unwrap_err();

        assert!(
            matches!(outside, ModuleSetupError::SortOutsideInventory { ref module, ref object }
                if module == &alpha && object == &other),
            "{outside}"
        );
        assert!(
            matches!(twice, ModuleSetupError::DuplicateSort { ref module, ref object, ref name }
                if module == &alpha && object == &item && name == "due"),
            "{twice}"
        );
    }

    #[test]
    fn one_sort_name_on_two_kinds_of_its_own_inventory_passes() {
        let alpha = ModuleKey::new("alpha").unwrap();
        let (item, shelf) = (object("stock"), shelf());
        assert!(
            check_sorts(
                &alpha,
                &task_on("stock"),
                [(&item, "status"), (&shelf, "status"), (&item, "due")]
            )
            .is_ok()
        );
    }

    #[test]
    fn planning_with_an_own_kind_passes() {
        let alpha = ModuleKey::new("alpha").unwrap();
        assert!(check_planning_kind(&alpha, &PlansWith("sand"), &catalog()).is_ok());
    }

    #[test]
    fn planning_with_a_foreign_kind_is_refused() {
        let beta = ModuleKey::new("beta").unwrap();
        for kind in ["sand", "gravel"] {
            let err = check_planning_kind(&beta, &PlansWith(kind), &catalog()).unwrap_err();
            assert!(
                matches!(err, ModuleSetupError::UndeclaredCapacityKind { ref module, kind: ref k }
                    if module == &beta && k.as_str() == kind),
                "{err}"
            );
        }
    }

    #[test]
    fn route_shape_ignores_parameter_names() {
        assert_eq!(route_shape("/a/{id}/b/{*rest}"), "/a/{}/b/{*}");
        assert_eq!(route_shape("/a/b"), "/a/b");
    }

    #[test]
    fn distinct_modules_pass() {
        let modules: Vec<Box<dyn Module>> = vec![Box::new(Fake {
            key: "alpha",
            api: things,
            kind: task(),
        })];
        assert!(check_modules(&core(), &modules).is_ok());
    }

    #[test]
    fn a_route_the_core_serves_is_rejected() {
        let modules: Vec<Box<dyn Module>> = vec![Box::new(Fake {
            key: "alpha",
            api: shadow,
            kind: task(),
        })];
        let err = check_modules(&core(), &modules).unwrap_err();
        assert!(matches!(
            err,
            ModuleSetupError::RouteCollision { ref path, ref owner, .. }
                if path == "/organizations" && owner == "the core"
        ));
    }

    #[test]
    fn two_modules_on_the_same_route_are_rejected() {
        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(Fake {
                key: "alpha",
                api: things,
                kind: task(),
            }),
            Box::new(Fake {
                key: "beta",
                api: things,
                kind: task(),
            }),
        ];
        let err = check_modules(&core(), &modules).unwrap_err();
        assert!(matches!(
            err,
            ModuleSetupError::RouteCollision { ref module, ref owner, .. }
                if module.as_str() == "beta" && owner == "module alpha"
        ));
    }

    #[test]
    fn a_key_registered_twice_is_rejected() {
        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(Fake {
                key: "alpha",
                api: things,
                kind: task(),
            }),
            Box::new(Fake {
                key: "alpha",
                api: shadow,
                kind: task(),
            }),
        ];
        assert!(matches!(
            check_modules(&core(), &modules),
            Err(ModuleSetupError::DuplicateKey(_))
        ));
    }
}
