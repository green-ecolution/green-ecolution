use std::{
    collections::HashMap,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use axum::{extract::State, http::StatusCode};
use domain::{
    Id, RepositoryError,
    authorization::ResourceKey,
    capacity::{CapacityKind, CapacityKindSpec},
    event_bus::{EventHandler, EventHandlerError},
    events::DomainEvent,
    module::{ModuleCount, ModuleKey, ModuleStatistics},
    organization::{Organization, OrganizationReader},
    planning::{PlanningError, PlanningProvider, ResolvedStop, StopRef},
    sensor_model::{AbilityKey, AbilityRange, AbilitySpec, SensorAbilityUnit},
    shared::coordinates::Coordinate,
    target::{TargetCatalog, TargetError, TargetKindSpec, TargetPurpose, TargetRef},
};
use module_kit::{
    access::ObjectAccess,
    error::ServiceError,
    http::{
        auth::AuthUserExtractor,
        extractors::{Json, Path},
    },
    module::{Module, ModuleBuildError, ModuleContext, ModuleRoutes, ModuleRuntime},
    ports::{PlanPort, TargetLifecycle},
    sensor_parsers::{PayloadError, ReadingIngest, SensorPayloadParser, normalize},
    settings::{ModuleSettingsReader, Setting, SettingsDeclaration},
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, migrate::Migrator};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

pub const KEY: &str = "test_module";
static MIGRATOR: Migrator = sqlx::migrate!("test_module/migrations");

/// What the tests observe from outside.
#[derive(Default)]
pub struct Probe {
    pub organizations_created: AtomicUsize,
    pub sensor_data_received: AtomicUsize,
    pub task_ran: AtomicBool,
    /// The module's own settings reader, as `build` received it.
    pub settings: OnceLock<Arc<dyn ModuleSettingsReader>>,
}

fn demand(liters: f64) -> Result<f64, domain::shared::error::ValidationError> {
    if (1.0..=1_000.0).contains(&liters) {
        Ok(liters)
    } else {
        Err(domain::shared::error::ValidationError::OutOfRange {
            field: "settings.demand",
            min: 1.0,
            max: 1_000.0,
            got: liters,
        })
    }
}

fn ttl(secs: i64) -> Result<i64, domain::shared::error::ValidationError> {
    if (3_600..=1_209_600).contains(&secs) {
        Ok(secs)
    } else {
        Err(domain::shared::error::ValidationError::OutOfRange {
            field: "settings.ttl_secs",
            min: 3_600.0,
            max: 1_209_600.0,
            got: secs as f64,
        })
    }
}

pub const DEMAND: Setting<f64, f64> = Setting::new("demand", "l", demand, |v| *v);
pub const TTL: Setting<i64, i64> = Setting::new("ttl_secs", "s", ttl, |v| *v);

pub struct TestModule {
    pub probe: Arc<Probe>,
    default_enabled: bool,
}

impl TestModule {
    pub fn new(probe: Arc<Probe>) -> Self {
        Self {
            probe,
            default_enabled: false,
        }
    }

    /// On by default, so the root and every new tenant may use it without a switch.
    pub fn switched_on(mut self) -> Self {
        self.default_enabled = true;
        self
    }
}

struct TestState {
    pool: PgPool,
    key: ModuleKey,
    things: ObjectAccess,
    plans: Arc<dyn PlanPort>,
    targets: Arc<dyn TargetLifecycle>,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct CreateThing {
    organization_id: Uuid,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct Thing {
    id: Uuid,
    organization_id: Uuid,
}

pub const THING: ResourceKey = ResourceKey::declare("test_module_thing");
pub const PLAN: ResourceKey = ResourceKey::declare("test_module_plan");

#[utoipa::path(post, path = "/test-module/things", request_body = CreateThing, responses((status = 201, body = Thing)))]
async fn create_thing(
    State(state): State<Arc<TestState>>,
    user: AuthUserExtractor,
    Json(req): Json<CreateThing>,
) -> Result<(StatusCode, Json<Thing>), ServiceError> {
    let org = state
        .things
        .create(user.caller(), Some(req.organization_id))
        .await?;
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO test_module_things (id, organization_id, label, latitude, longitude)
         VALUES ($1, $2, COALESCE($3, 'thing'), $4, $5)",
    )
    .bind(id)
    .bind(org.value())
    .bind(req.label)
    .bind(req.latitude)
    .bind(req.longitude)
    .execute(&state.pool)
    .await
    .map_err(|e| ServiceError::from(domain::RepositoryError::from(e)))?;
    Ok((
        StatusCode::CREATED,
        Json(Thing {
            id,
            organization_id: org.value(),
        }),
    ))
}

#[utoipa::path(get, path = "/test-module/things", responses((status = 200, body = Vec<Thing>)))]
async fn list_things(
    State(state): State<Arc<TestState>>,
    user: AuthUserExtractor,
) -> Result<Json<Vec<Thing>>, ServiceError> {
    let visible = state.things.list(user.caller()).await?;
    let orgs = visible.into_raw_ids().unwrap_or_default();
    let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, organization_id FROM test_module_things WHERE organization_id = ANY($1)",
    )
    .bind(&orgs)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| ServiceError::from(domain::RepositoryError::from(e)))?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, organization_id)| Thing {
                id,
                organization_id,
            })
            .collect(),
    ))
}

#[utoipa::path(delete, path = "/test-module/things/{id}", params(("id" = Uuid, Path)), responses((status = 204)))]
async fn delete_thing(
    State(state): State<Arc<TestState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    let org: Uuid =
        sqlx::query_scalar("SELECT organization_id FROM test_module_things WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| ServiceError::from(RepositoryError::from(e)))?
            .ok_or(ServiceError::Repository(RepositoryError::NotFound))?;
    state.things.delete(user.caller(), Id::new(org)).await?;
    state
        .plans
        .remove_stop(&state.key, StopRef::new(id))
        .await?;
    sqlx::query("DELETE FROM test_module_things WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|e| ServiceError::from(RepositoryError::from(e)))?;
    state.targets.deleted(&ThingCatalog::target(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn routes() -> OpenApiRouter<Arc<TestState>> {
    OpenApiRouter::new()
        .routes(routes!(create_thing, list_things))
        .routes(routes!(delete_thing))
}

/// The test module's own capacity kind; a tour must unload before it returns.
pub const THING_LOAD: &str = "thing_load";
/// A second declared kind no plan uses, so a vehicle can carry two kinds.
pub const THING_SPACE: &str = "thing_space";

/// Collection tours over things: every thing takes one unit of load.
struct ThingPlanning {
    pool: PgPool,
    organizations: Arc<dyn OrganizationReader>,
}

#[async_trait::async_trait]
impl PlanningProvider for ThingPlanning {
    fn capacity_kind(&self) -> CapacityKind {
        CapacityKind::new(THING_LOAD).expect("valid kind")
    }

    fn plan_resource(&self) -> ResourceKey {
        PLAN
    }

    async fn resolve_stops(
        &self,
        stops: &[StopRef],
        org: Id<Organization>,
    ) -> Result<Vec<ResolvedStop>, PlanningError> {
        let ids: Vec<Uuid> = stops.iter().map(StopRef::value).collect();
        let rows: Vec<(Uuid, Uuid, String, Option<f64>, Option<f64>)> = sqlx::query_as(
            "SELECT id, organization_id, label, latitude, longitude FROM test_module_things
             WHERE id = ANY($1)",
        )
        .bind(&ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::from)?;
        let hierarchy = self.organizations.hierarchy().await?;
        stops
            .iter()
            .map(|stop| {
                let (_, owner, label, lat, lng) = rows
                    .iter()
                    .find(|(id, ..)| *id == stop.value())
                    .ok_or(PlanningError::UnknownStop(*stop))?;
                if !hierarchy.is_descendant_or_self(Id::new(*owner), org) {
                    return Err(PlanningError::OrganizationMismatch);
                }
                let location = match (lat, lng) {
                    (Some(lat), Some(lng)) => Some(
                        Coordinate::new(*lat, *lng)
                            .map_err(|e| PlanningError::Repository(e.into()))?,
                    ),
                    _ => None,
                };
                Ok(ResolvedStop {
                    stop: *stop,
                    label: label.clone(),
                    location,
                    demand: 1.0,
                })
            })
            .collect()
    }
}

pub const THING_KIND: &str = "thing";
/// Declared, but takes neither sensors nor comments.
pub const PLAIN_KIND: &str = "plain";

const THING_KINDS: [TargetKindSpec; 2] = [
    TargetKindSpec {
        kind: THING_KIND,
        accepts_sensors: true,
        commentable: true,
        resource: THING,
    },
    TargetKindSpec {
        kind: PLAIN_KIND,
        accepts_sensors: false,
        commentable: false,
        resource: THING,
    },
];

/// Things as targets, so tests can attach core objects to another module's rows.
struct ThingCatalog {
    pool: PgPool,
}

impl ThingCatalog {
    fn ids(targets: &[TargetRef]) -> Vec<Uuid> {
        targets
            .iter()
            .filter(|t| t.module.as_str() == KEY && t.kind.as_str() == THING_KIND)
            .map(|t| t.id)
            .collect()
    }

    fn target(id: Uuid) -> TargetRef {
        TargetRef::new(KEY, THING_KIND, id).expect("static keys are valid")
    }
}

#[async_trait::async_trait]
impl TargetCatalog for ThingCatalog {
    fn kinds(&self) -> &'static [TargetKindSpec] {
        &THING_KINDS
    }

    async fn admit(
        &self,
        target: &TargetRef,
        _purpose: TargetPurpose,
    ) -> Result<Id<Organization>, TargetError> {
        if target.kind.as_str() != THING_KIND {
            return Err(TargetError::NotFound);
        }
        let org: Option<Uuid> =
            sqlx::query_scalar("SELECT organization_id FROM test_module_things WHERE id = $1")
                .bind(target.id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| TargetError::Repository(e.into()))?;
        org.map(Id::new).ok_or(TargetError::NotFound)
    }

    async fn locate(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, Coordinate>, RepositoryError> {
        let rows: Vec<(Uuid, f64, f64)> = sqlx::query_as(
            "SELECT id, latitude, longitude FROM test_module_things
             WHERE id = ANY($1) AND latitude IS NOT NULL AND longitude IS NOT NULL",
        )
        .bind(Self::ids(targets))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|(id, lat, lng)| Ok((Self::target(id), Coordinate::new(lat, lng)?)))
            .collect()
    }

    async fn label(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, String>, RepositoryError> {
        let rows: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, label FROM test_module_things WHERE id = ANY($1)")
                .bind(Self::ids(targets))
                .fetch_all(&self.pool)
                .await?;
        Ok(rows
            .into_iter()
            .map(|(id, label)| (Self::target(id), label))
            .collect())
    }
}

/// Counts things, so the statistics endpoint has a module count to report.
struct ThingStatistics {
    pool: PgPool,
}

#[async_trait::async_trait]
impl ModuleStatistics for ThingStatistics {
    async fn counts(&self) -> Result<Vec<ModuleCount>, RepositoryError> {
        let things: i64 = sqlx::query_scalar("SELECT count(*) FROM test_module_things")
            .fetch_one(&self.pool)
            .await?;
        Ok(vec![ModuleCount {
            kind: THING_KIND,
            count: things,
        }])
    }
}

struct CountOrganizations(Arc<Probe>);

#[async_trait::async_trait]
impl EventHandler for CountOrganizations {
    fn name(&self) -> &str {
        "test_module.count_organizations"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        match event {
            DomainEvent::OrganizationCreated { .. } => {
                self.0.organizations_created.fetch_add(1, Ordering::SeqCst);
            }
            DomainEvent::SensorDataReceived(_) => {
                self.0.sensor_data_received.fetch_add(1, Ordering::SeqCst);
            }
            _ => {}
        }
        Ok(vec![])
    }
}

impl Module for TestModule {
    fn kind(&self) -> domain::module::ModuleKind {
        domain::module::ModuleKind::Task { builds_on: None }
    }
    fn key(&self) -> ModuleKey {
        ModuleKey::new(KEY).expect("the test module key is valid")
    }

    fn resources(&self) -> &'static [ResourceKey] {
        &[THING, PLAN]
    }

    fn capacity_kinds(&self) -> Vec<CapacityKindSpec> {
        vec![
            CapacityKindSpec {
                kind: CapacityKind::new(THING_LOAD).expect("valid kind"),
                unit: "units",
                returns_replenished: true,
            },
            CapacityKindSpec {
                kind: CapacityKind::new(THING_SPACE).expect("valid kind"),
                unit: "units",
                returns_replenished: false,
            },
        ]
    }

    fn sensor_abilities(&self) -> Vec<AbilitySpec> {
        vec![AbilitySpec {
            key: AbilityKey::new(TEST_LEVEL).expect("valid ability key"),
            unit: SensorAbilityUnit::Centimeter,
            range: Some(AbilityRange {
                min: 0.0,
                max: 500.0,
            }),
            jump_limit_per_hour: None,
            counts_for_defect_streak: true,
        }]
    }

    fn default_enabled(&self) -> bool {
        self.default_enabled
    }

    fn openapi(&self) -> utoipa::openapi::OpenApi {
        routes().into_openapi()
    }

    fn migrations(&self) -> Vec<sqlx::migrate::Migration> {
        MIGRATOR.iter().cloned().collect()
    }

    fn settings(
        &self,
        _config: &module_kit::config::ModuleConfig,
    ) -> Result<SettingsDeclaration, ModuleBuildError> {
        let invalid = |e: domain::shared::error::ValidationError| ModuleBuildError {
            module: self.key(),
            reason: e.to_string(),
        };
        SettingsDeclaration::new()
            .field(DEMAND, 80.0)
            .and_then(|d| d.field(TTL, 86_400))
            .map_err(invalid)
    }

    fn build(&self, ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let _ = self.probe.settings.set(ctx.own_settings.clone());
        let state = Arc::new(TestState {
            pool: ctx.pool.clone(),
            key: ctx.access.key().clone(),
            things: ctx.object_access(THING),
            plans: ctx.plans.clone(),
            targets: ctx.targets.clone(),
        });
        let mut runtime = ModuleRuntime::new(ModuleRoutes {
            public: OpenApiRouter::new(),
            protected: routes().with_state(state),
        });
        runtime.targets = Some(Arc::new(ThingCatalog {
            pool: ctx.pool.clone(),
        }));
        runtime.planning = Some(Arc::new(ThingPlanning {
            pool: ctx.pool.clone(),
            organizations: ctx.organizations.clone(),
        }));
        runtime.statistics = Some(Arc::new(ThingStatistics {
            pool: ctx.pool.clone(),
        }));
        runtime
            .event_handlers
            .push(Arc::new(CountOrganizations(self.probe.clone())));
        runtime.sensor_parsers.push(Arc::new(TestLevelParser));
        let probe = self.probe.clone();
        runtime.background_tasks.push(Box::pin(async move {
            probe.task_ran.store(true, Ordering::SeqCst);
        }));
        Ok(runtime)
    }
}

/// Claims a path the core already serves; only used to prove startup refuses it.
pub struct CollidingModule;

#[utoipa::path(get, path = "/organizations")]
async fn shadow() {}

impl Module for CollidingModule {
    fn kind(&self) -> domain::module::ModuleKind {
        domain::module::ModuleKind::Task { builds_on: None }
    }
    fn key(&self) -> ModuleKey {
        ModuleKey::new("colliding").expect("valid key")
    }
    fn default_enabled(&self) -> bool {
        false
    }
    fn openapi(&self) -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new()
            .routes(routes!(shadow))
            .into_openapi()
    }
    fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        Ok(ModuleRuntime::new(ModuleRoutes::empty()))
    }
}

pub const LEVEL_MODEL: &str = "Test-Level";
/// Measures the test level at 40 and 80 cm; no parser reads it.
pub const PROBE_MODEL: &str = "Test-Probe";
/// Declared by the test module only, so no registered module covers it.
pub const TEST_LEVEL: &str = "test_level";

pub struct TestLevelParser;

impl SensorPayloadParser for TestLevelParser {
    fn model_name(&self) -> &'static str {
        LEVEL_MODEL
    }

    fn parse(
        &self,
        model: &domain::sensor_model::SensorModel,
        body: &serde_json::Value,
        sensor_id: domain::sensor::SensorId,
    ) -> Result<ReadingIngest, PayloadError> {
        let centimeters = body
            .get("level_cm")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| PayloadError("missing level_cm".into()))?;
        Ok(ReadingIngest {
            sensor_id,
            raw_payload: body.clone(),
            normalized: normalize(model, TEST_LEVEL, 0, centimeters)
                .into_iter()
                .collect(),
        })
    }
}

/// Registers only a sensor parser; used to prove startup refuses a second parser for one model.
pub struct ParserOnlyModule {
    key: &'static str,
    model: &'static str,
}

impl ParserOnlyModule {
    pub fn new(key: &'static str, model: &'static str) -> Self {
        Self { key, model }
    }
}

struct FixedModelParser(&'static str);

impl SensorPayloadParser for FixedModelParser {
    fn model_name(&self) -> &'static str {
        self.0
    }

    fn parse(
        &self,
        _model: &domain::sensor_model::SensorModel,
        _body: &serde_json::Value,
        _sensor_id: domain::sensor::SensorId,
    ) -> Result<ReadingIngest, PayloadError> {
        Err(PayloadError("not used".into()))
    }
}

impl Module for ParserOnlyModule {
    fn kind(&self) -> domain::module::ModuleKind {
        domain::module::ModuleKind::Task { builds_on: None }
    }
    fn key(&self) -> ModuleKey {
        ModuleKey::new(self.key).expect("valid key")
    }
    fn default_enabled(&self) -> bool {
        false
    }
    fn openapi(&self) -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new().into_openapi()
    }
    fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
        runtime
            .sensor_parsers
            .push(Arc::new(FixedModelParser(self.model)));
        Ok(runtime)
    }
}

macro_rules! bare_module {
    ($(#[$doc:meta])* $name:ident, $key:literal, $kind:expr) => {
        $(#[$doc])*
        pub struct $name;

        impl Module for $name {
            fn kind(&self) -> domain::module::ModuleKind {
                $kind
            }
            fn key(&self) -> ModuleKey {
                ModuleKey::new($key).expect("valid key")
            }
            fn default_enabled(&self) -> bool {
                false
            }
            fn openapi(&self) -> utoipa::openapi::OpenApi {
                OpenApiRouter::<()>::new().into_openapi()
            }
            fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
                Ok(ModuleRuntime::new(ModuleRoutes::empty()))
            }
        }
    };
}

bare_module!(
    /// An inventory without routes or resources.
    StockModule,
    "stock",
    domain::module::ModuleKind::Inventory
);

bare_module!(
    /// A task that builds on [`StockModule`].
    ChoreModule,
    "chore",
    domain::module::ModuleKind::Task {
        builds_on: Some(ModuleKey::new("stock").expect("valid key")),
    }
);

/// Declares capacity kinds and may plan with one; used to prove the startup
/// checks on capacity kinds.
pub struct CapacityModule {
    key: &'static str,
    declares: &'static [&'static str],
    plans_with: Option<&'static str>,
}

impl CapacityModule {
    pub fn new(
        key: &'static str,
        declares: &'static [&'static str],
        plans_with: Option<&'static str>,
    ) -> Self {
        Self {
            key,
            declares,
            plans_with,
        }
    }
}

struct FixedKindPlanning(&'static str);

#[async_trait::async_trait]
impl PlanningProvider for FixedKindPlanning {
    fn capacity_kind(&self) -> CapacityKind {
        CapacityKind::new(self.0).expect("valid kind")
    }

    fn plan_resource(&self) -> ResourceKey {
        PLAN
    }

    async fn resolve_stops(
        &self,
        _stops: &[StopRef],
        _org: Id<Organization>,
    ) -> Result<Vec<ResolvedStop>, PlanningError> {
        Ok(vec![])
    }
}

impl Module for CapacityModule {
    fn kind(&self) -> domain::module::ModuleKind {
        domain::module::ModuleKind::Task { builds_on: None }
    }
    fn key(&self) -> ModuleKey {
        ModuleKey::new(self.key).expect("valid key")
    }
    fn default_enabled(&self) -> bool {
        false
    }
    fn openapi(&self) -> utoipa::openapi::OpenApi {
        OpenApiRouter::<()>::new().into_openapi()
    }
    fn capacity_kinds(&self) -> Vec<CapacityKindSpec> {
        self.declares
            .iter()
            .map(|kind| CapacityKindSpec {
                kind: CapacityKind::new(kind).expect("valid kind"),
                unit: "l",
                returns_replenished: false,
            })
            .collect()
    }
    fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let mut runtime = ModuleRuntime::new(ModuleRoutes::empty());
        runtime.planning = self
            .plans_with
            .map(|kind| Arc::new(FixedKindPlanning(kind)) as Arc<dyn PlanningProvider>);
        Ok(runtime)
    }
}
