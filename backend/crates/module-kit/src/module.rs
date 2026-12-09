//! The module contract: what a module implements, what it is given at startup
//! and what it hands back.

use std::{future::Future, pin::Pin, sync::Arc};

use domain::{
    authorization::ResourceKey,
    capacity::CapacityKindSpec,
    event_bus::{EventBus, EventHandler},
    module::{DashboardProvider, ModuleKey, ModuleKind, ModuleStatistics},
    organization::OrganizationReader,
    planning::PlanningProvider,
    region::RegionReader,
    role::RoleTemplateDeclaration,
    sensor::SensorReadingReader,
    sensor_model::AbilitySpec,
    settings::SettingsResolver,
    target::{TargetCatalog, TargetKind},
};
use sqlx::PgPool;
use utoipa::{PartialSchema, ToSchema, openapi::tag::TagBuilder};
use utoipa_axum::router::OpenApiRouter;

use crate::{
    access::{ModuleAccess, ObjectAccess},
    config::ModuleConfig,
    http::{error::ErrorBody, plugin::PluginAuthenticator},
    lifecycle::{ObjectKindRef, ObjectLifecycle, ObjectParticipant},
    list::{
        contributed::{FilterRegistry, ObjectFilter, ObjectFilters},
        contributed_sort::{ObjectSort, ObjectSorts, SortRegistry},
    },
    ports::{Authorizer, PlanPort, SensorPort, TargetLifecycle, UserDirectory},
    provided::ProvidedPorts,
    seeds::{Seed, SeedSetupError},
    sensor_parsers::SensorPayloadParser,
    settings::{ModuleSettingsReader, SettingsDeclaration},
};

pub type BackgroundTask = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;

pub trait Module: Send + Sync {
    fn key(&self) -> ModuleKey;
    fn kind(&self) -> ModuleKind;
    /// The root organization's switch where it stored none of its own; tenants
    /// do not inherit it.
    fn default_enabled(&self) -> bool;
    /// Built from the same routes as the runtime router but without state, so
    /// `dump-openapi` needs no database. Paths are relative to the key.
    fn openapi(&self) -> utoipa::openapi::OpenApi;
    /// Resources this module adds to the permission catalog.
    fn resources(&self) -> &'static [ResourceKey] {
        &[]
    }
    fn migrations(&self) -> Vec<sqlx::migrate::Migration> {
        Vec::new()
    }
    /// The tables this module owns and alone may write, wherever their
    /// migration lives; the core and other modules do not query them.
    fn owned_tables(&self) -> &'static [&'static str] {
        &[]
    }
    /// Static like `resources`: vehicle and station services check against
    /// the catalog before any module is built.
    fn capacity_kinds(&self) -> Vec<CapacityKindSpec> {
        Vec::new()
    }
    /// Static like `resources`: the sensor repository and service read the
    /// plausibility rules before any module is built.
    fn sensor_abilities(&self) -> Vec<AbilitySpec> {
        Vec::new()
    }
    /// Read before `build`; reconciled with the stored templates at every start.
    fn role_templates(&self) -> RoleTemplateDeclaration {
        RoleTemplateDeclaration::new()
    }
    /// Demo and development data, applied by `migrate seed` in name order
    /// together with the core's and the other modules' seeds.
    fn seeds(&self) -> Result<Vec<Seed>, SeedSetupError> {
        Ok(Vec::new())
    }
    /// The module's settings with their instance defaults. Read before `build`,
    /// so the core can serve them and hand the module its typed reader.
    fn settings(&self, _config: &ModuleConfig) -> Result<SettingsDeclaration, ModuleBuildError> {
        Ok(SettingsDeclaration::new())
    }
    fn build(&self, ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError>;
}

#[derive(Clone)]
pub struct ModuleContext {
    pub pool: PgPool,
    pub event_bus: Arc<dyn EventBus>,
    pub authorization: Arc<dyn Authorizer>,
    pub organizations: Arc<dyn OrganizationReader>,
    pub settings: Arc<dyn SettingsResolver>,
    /// The module's own declared settings, resolved for an organization.
    pub own_settings: Arc<dyn ModuleSettingsReader>,
    pub access: ModuleAccess,
    pub users: Arc<dyn UserDirectory>,
    pub config: ModuleConfig,
    /// An event handler must hold this as `Weak` (or not at all): the service owns the
    /// event bus, so a strong reference keeps the whole graph alive.
    pub sensors: Arc<dyn SensorPort>,
    /// Same rule as `sensors`: hold as `Weak` in event handlers.
    pub plans: Arc<dyn PlanPort>,
    /// For handlers that read the readings an event points at.
    pub sensor_readings: Arc<dyn SensorReadingReader>,
    pub regions: Arc<dyn RegionReader>,
    /// Same rule as `sensors`: hold as `Weak` in event handlers.
    pub targets: Arc<dyn TargetLifecycle>,
    pub plugin_auth: PluginAuthenticator,
    /// The ports of the inventory this task builds on, per-consumer ports
    /// already bound to this task; empty for inventories and for tasks
    /// without `builds_on`.
    pub inventory_ports: ProvidedPorts,
    /// For an inventory deleting or transferring its own objects, so the tasks
    /// built on it take part; refuses objects of another module. It reaches the
    /// core services like `targets`, so the same rule holds: an event handler
    /// or participant must not hold it, or a port built on it, strongly.
    pub lifecycle: ObjectLifecycle,
    /// The filters tasks register on this inventory's objects; read them
    /// through `object_filters`.
    pub filters: FilterRegistry,
    /// The sorts tasks register on this inventory's objects; read them
    /// through `object_sorts`.
    pub sorts: SortRegistry,
}

impl ModuleContext {
    pub fn object_access(&self, resource: ResourceKey) -> ObjectAccess {
        ObjectAccess::new(self.access.clone(), self.users.clone(), resource)
    }

    /// The filters tasks registered on `kind`, one of this inventory's own
    /// object kinds.
    pub fn object_filters(&self, kind: &str) -> Result<ObjectFilters, ModuleBuildError> {
        Ok(ObjectFilters::new(
            self.own_object(kind)?,
            self.access.authorization(),
            self.access.activation(),
            self.filters.clone(),
        ))
    }

    /// The sorts tasks registered on `kind`, one of this inventory's own
    /// object kinds.
    pub fn object_sorts(&self, kind: &str) -> Result<ObjectSorts, ModuleBuildError> {
        Ok(ObjectSorts::new(
            self.own_object(kind)?,
            self.access.authorization(),
            self.access.activation(),
            self.sorts.clone(),
        ))
    }

    fn own_object(&self, kind: &str) -> Result<ObjectKindRef, ModuleBuildError> {
        let kind = TargetKind::new(kind).map_err(|err| ModuleBuildError {
            module: self.config.key().clone(),
            reason: err.to_string(),
        })?;
        Ok(ObjectKindRef {
            module: self.access.key().clone(),
            kind,
        })
    }

    /// A port that commands the inventory reaches the core services through
    /// the inventory's lifecycle, which own the event bus: an event handler or
    /// participant holds it as `Weak` or takes a separate read port.
    pub fn port<P: ?Sized + Send + Sync + 'static>(&self) -> Result<Arc<P>, ModuleBuildError> {
        self.inventory_ports
            .get::<P>()
            .ok_or_else(|| missing_port::<P>(self.config.key()))
    }

    /// The module's own `modules.<key>` section, minus `default_enabled`.
    pub fn module_config<T: serde::de::DeserializeOwned>(&self) -> Result<T, ModuleBuildError> {
        self.config.parse()
    }
}

fn missing_port<P: ?Sized>(module: &ModuleKey) -> ModuleBuildError {
    ModuleBuildError {
        module: module.clone(),
        reason: format!(
            "the inventory provides no port {}",
            std::any::type_name::<P>()
        ),
    }
}

/// The module's spec from its stateless routes plus its tag descriptions;
/// `ErrorBody` is registered so the shared response sets resolve their refs.
pub fn openapi_of<S: Clone + Send + Sync + 'static>(
    routes: OpenApiRouter<S>,
    tags: &[(&'static str, &'static str)],
) -> utoipa::openapi::OpenApi {
    let mut api = routes.into_openapi();
    api.tags = Some(
        tags.iter()
            .map(|(name, description)| {
                TagBuilder::new()
                    .name(*name)
                    .description(Some(*description))
                    .build()
            })
            .collect(),
    );
    let components = api.components.get_or_insert_with(Default::default);
    components
        .schemas
        .insert(ErrorBody::name().into_owned(), ErrorBody::schema());
    api
}

/// Routes relative to `/api/v1/<key>`; a root route declares `path = ""` and
/// is served as `/api/v1/<key>`. `protected` runs behind the same
/// authentication layer as the core's protected routes. Both carry their
/// state already (`.with_state(..)`), so module handlers cannot extract the
/// core's `AppState`.
pub struct ModuleRoutes {
    pub public: OpenApiRouter,
    pub protected: OpenApiRouter,
}

impl ModuleRoutes {
    pub fn empty() -> Self {
        Self {
            public: OpenApiRouter::new(),
            protected: OpenApiRouter::new(),
        }
    }
}

pub struct ModuleRuntime {
    pub routes: ModuleRoutes,
    pub event_handlers: Vec<Arc<dyn EventHandler>>,
    /// Spawned once at startup, like the core's sweeps.
    pub background_tasks: Vec<BackgroundTask>,
    pub targets: Option<Arc<dyn TargetCatalog>>,
    pub planning: Option<Arc<dyn PlanningProvider>>,
    pub statistics: Option<Arc<dyn ModuleStatistics>>,
    pub dashboard: Option<Arc<dyn DashboardProvider>>,
    /// Decoders for the module's own sensor models, used by the MQTT ingestor.
    pub sensor_parsers: Vec<Arc<dyn SensorPayloadParser>>,
    /// Ports the tasks built on this inventory can fetch with `ModuleContext::port`.
    pub provided: ProvidedPorts,
    /// Only for objects of the inventory this task builds on.
    pub participants: Vec<(ObjectKindRef, Arc<dyn ObjectParticipant>)>,
    /// Only for objects of the inventory this task builds on; the name is
    /// unique per object kind.
    pub filters: Vec<(ObjectKindRef, Arc<dyn ObjectFilter>)>,
    /// Only for objects of the inventory this task builds on; the name is
    /// unique per object kind.
    pub sorts: Vec<(ObjectKindRef, Arc<dyn ObjectSort>)>,
}

impl ModuleRuntime {
    pub fn new(routes: ModuleRoutes) -> Self {
        Self {
            routes,
            event_handlers: Vec::new(),
            background_tasks: Vec::new(),
            targets: None,
            planning: None,
            statistics: None,
            dashboard: None,
            sensor_parsers: Vec::new(),
            provided: ProvidedPorts::default(),
            participants: Vec::new(),
            filters: Vec::new(),
            sorts: Vec::new(),
        }
    }

    /// One port shared by every task built on this inventory; for ports that
    /// do not care which task calls them. A port that commands the inventory
    /// holds its lifecycle, so tasks keep it out of event handlers and
    /// participants (see `ModuleContext::port`).
    pub fn provide<P: ?Sized + Send + Sync + 'static>(&mut self, port: Arc<P>) {
        self.provided.insert(port);
    }

    /// Called once per task at startup with the task's key, so a port that
    /// commands the inventory knows which task started a change instead of
    /// trusting a key the caller passes. The `Weak` rule of
    /// `ModuleContext::port` applies to the ports it makes.
    pub fn provide_for<P: ?Sized + Send + Sync + 'static>(
        &mut self,
        factory: impl Fn(&ModuleKey) -> Arc<P> + Send + Sync + 'static,
    ) {
        self.provided.insert_for(factory);
    }
}

#[derive(Debug, thiserror::Error)]
#[error("module {module} failed to build: {reason}")]
pub struct ModuleBuildError {
    pub module: ModuleKey,
    pub reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[utoipa::path(get, path = "/things", responses((status = 200, description = "ok")))]
    async fn list_things() {}

    trait Probe {}

    #[test]
    fn port_names_the_missing_trait() {
        let err = missing_port::<dyn Probe>(&ModuleKey::new("chore").unwrap());

        assert!(
            err.reason.contains("module::tests::Probe"),
            "{}",
            err.reason
        );
    }

    #[test]
    fn openapi_of_carries_paths_and_tags() {
        let routes = OpenApiRouter::<()>::new().routes(utoipa_axum::routes!(list_things));

        let api = openapi_of(routes, &[("Things", "All the things")]);

        assert!(api.paths.paths.contains_key("/things"));
        let tags = api.tags.unwrap();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "Things");
        assert_eq!(tags[0].description.as_deref(), Some("All the things"));
        assert!(api.components.unwrap().schemas.contains_key("ErrorBody"));
    }
}
