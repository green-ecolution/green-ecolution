use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::net::TcpListener;

use crate::{
    configuration::{CorsSettings, DatabaseSettings, ModuleSettings, Settings},
    http::{
        AppOrigins, AppState, FeatureFlags, OidcSwaggerSettings,
        auth::AuthLayer,
        extractors::{PluginAuthenticator, StoredPluginKeys},
        router,
    },
    infra::{
        self,
        health::{
            DefaultReadiness, HealthProbe, feature_probe::FeatureProbe,
            keycloak_probe::KeycloakProbe, mqtt_probe::MqttProbe, pg_probe::PgProbe,
            spawn as spawn_health,
        },
        keycloak::{AuthStack, JwksProvider},
        mqtt::MqttHealthState,
        pg_comment::PgCommentRepository,
        pg_operation_plan::PgOperationPlanRepository,
        pg_organization::PgOrganizationRepository,
        pg_plugin::PgPluginRepository,
        pg_region::PgRegionRepository,
        pg_role::PgRoleRepository,
        pg_sensor::PgSensorRepository,
        pg_sensor_model::PgSensorModelRepository,
        pg_settings::PgSettingsRepository,
        pg_start_point::PgStartPointRepository,
        pg_vehicle::PgVehicleRepository,
        statistics_repo::PgStatisticsRepo,
        system_info::DefaultSystemInfoProvider,
        update_checker::UpdateChecker,
    },
    module::{Module, contributions::ModuleContributions},
    service::{
        authorization::AuthorizationService,
        comment_service::CommentService,
        event_bus::{EventBus, InMemoryEventBus},
        operation_execution_service::OperationExecutionService,
        operation_plan_service::OperationPlanService,
        organization_service::OrganizationService,
        planning::PlanningRegistry,
        plugin_proxy_policy::ProxyPolicy,
        plugin_proxy_service::PluginProxyService,
        plugin_sensor_ingest_service::PluginSensorIngestService,
        plugin_service::PluginService,
        plugin_view_ticket_service::PluginViewTicketService,
        region_service::RegionService,
        role_service::RoleService,
        sensor_service::SensorService,
        start_point_service::StartPointService,
        user_service::UserService,
        vehicle_service::VehicleService,
    },
};
use domain::info::{
    HealthSnapshotReader, ReadinessReader, ServiceName, StatisticsReader, SystemInfoProvider,
};
use domain::{
    authorization::ResourceCatalog,
    capacity::CapacityCatalog,
    module::ModuleKey,
    role::{RoleTemplateCatalog, TemplateChange},
    sensor_model::AbilityCatalog,
};

pub struct Application {
    port: u16,
    listener: TcpListener,
    state: Arc<AppState>,
    base_url: url::Url,
    cors: CorsSettings,
    auth_layer: AuthLayer,
    oidc_swagger: OidcSwaggerSettings,
    request_timeout: Duration,
    _jwks: Arc<JwksProvider>,
    shutdown_tx: tokio::sync::watch::Sender<bool>,
    mqtt_handle: Option<tokio::task::JoinHandle<()>>,
    module_mounts: Vec<crate::module::ModuleMount>,
    event_bus: Arc<dyn EventBus>,
}

impl Application {
    pub async fn build(
        pool: PgPool,
        address: &str,
        settings: Settings,
        modules: Vec<Box<dyn Module>>,
    ) -> Result<Self, std::io::Error> {
        crate::module::check_modules(&crate::http::v1::core_openapi(), &modules).map_err(
            |err| std::io::Error::new(std::io::ErrorKind::InvalidInput, err.to_string()),
        )?;
        let resource_catalog = Arc::new(
            ResourceCatalog::new(modules.iter().flat_map(|m| m.resources().iter().copied()))
                .map_err(|e| std::io::Error::other(format!("invalid resource catalog: {e}")))?,
        );
        let role_templates = Arc::new(
            crate::service::role_templates::build_catalog(&modules)
                .map_err(|e| std::io::Error::other(format!("invalid role templates: {e}")))?,
        );
        let template_changes = infra::pg_role_templates::PgRoleTemplates::new(pool.clone())
            .reconcile(&role_templates)
            .await
            .map_err(|e| std::io::Error::other(format!("role template reconcile failed: {e}")))?;
        for (key, change) in &template_changes {
            match change {
                TemplateChange::Create => {
                    tracing::info!(template = %key.as_str(), "role template created");
                }
                TemplateChange::Extend { previous, next } => {
                    tracing::info!(
                        template = %key.as_str(),
                        added = ?next.difference(previous).collect::<Vec<_>>(),
                        "role template extended"
                    );
                }
                TemplateChange::Unchanged => {}
            }
        }
        let capacity_catalog = Arc::new(
            CapacityCatalog::new(modules.iter().flat_map(|m| {
                let key = m.key();
                m.capacity_kinds()
                    .into_iter()
                    .map(move |spec| (key.clone(), spec))
            }))
            .map_err(|e| std::io::Error::other(format!("invalid capacity catalog: {e}")))?,
        );
        let ability_catalog = Arc::new(
            AbilityCatalog::new(modules.iter().flat_map(|m| m.sensor_abilities()))
                .map_err(|e| std::io::Error::other(format!("invalid ability catalog: {e}")))?,
        );
        for configured in settings.modules.keys() {
            if !modules.iter().any(|m| m.key().as_str() == configured) {
                tracing::warn!(module = %configured, "modules.{configured} is configured but no such module is registered");
            }
        }
        let AuthStack {
            user_repo,
            auth_layer,
            jwks,
        } = infra::keycloak::build(&settings.auth).await?;
        let token_validator = auth_layer.validator.clone();

        let probe_http_client =
            build_http_client(Duration::from_secs(settings.info.health_probe_timeout_secs));
        let update_checker = Arc::new(UpdateChecker::new(
            env!("CARGO_PKG_VERSION").to_string(),
            settings.info.update_check_repo.clone(),
        ));
        let info_provider: Arc<dyn SystemInfoProvider> = Arc::new(DefaultSystemInfoProvider::new(
            &settings,
            update_checker.clone(),
        ));

        let sensor_offline_after = chrono::Duration::seconds(
            i64::try_from(settings.sensor.offline_after_secs).unwrap_or(i64::MAX),
        );
        let repos = Repositories::build(
            &pool,
            sensor_offline_after,
            settings.sensor.defect_streak,
            &resource_catalog,
            &ability_catalog,
        );
        let defaults = instance_defaults(&settings)?;
        let settings_repo = Arc::new(PgSettingsRepository::new(
            pool.clone(),
            defaults,
            repos.organization_reader.clone(),
        ));
        let profile_repo = Arc::new(infra::pg_user_profile::PgUserProfileRepository::new(
            pool.clone(),
        ));
        let settings_service = Arc::new(crate::service::settings_service::SettingsService::new(
            settings_repo.clone(),
            settings_repo.clone(),
            settings_repo.clone(),
            profile_repo.clone(),
            defaults,
        ));
        let registered_modules = registered_modules(&modules, &settings.modules);
        let module_activation_repo = Arc::new(
            crate::infra::pg_module_activation::PgModuleActivationRepository::new(
                pool.clone(),
                repos.organization_reader.clone(),
                registered_modules.clone(),
            ),
        );
        let module_activation_service = Arc::new(
            crate::service::module_activation_service::ModuleActivationService::new(
                module_activation_repo.clone(),
                module_activation_repo.clone(),
                module_activation_repo.clone(),
                repos.organization_reader.clone(),
                registered_modules
                    .into_iter()
                    .map(|(key, registered)| (key, registered.kind))
                    .collect(),
            ),
        );
        let user_service = Arc::new(UserService::new(
            user_repo.clone(),
            profile_repo.clone(),
            profile_repo.clone(),
            repos.role_reader.clone(),
            repos.role_writer.clone(),
            repos.organization_reader.clone(),
            repos.organization_writer.clone(),
            Arc::new(crate::infra::initial_password::RandomInitialPassword),
            settings.auth.enabled,
        ));
        let event_bus = Arc::new(crate::service::event_bus::DeferredEventBus::new());
        let route_optimizer: Option<Arc<dyn domain::routing::RouteOptimizer>> =
            settings.routing.enabled.then(|| {
                Arc::new(infra::streamlet::StreamletRouteOptimizer::new(
                    &settings.routing,
                )) as Arc<dyn domain::routing::RouteOptimizer>
            });
        let turn_by_turn: Arc<dyn domain::routing::TurnByTurnRouter> = Arc::new(
            infra::valhalla::ValhallaTurnByTurnRouter::new(&settings.routing),
        );
        let targets = Arc::new(crate::service::targets::TargetRegistry::new());
        let planning = Arc::new(PlanningRegistry::new());
        let statistics = Arc::new(crate::service::statistics_registry::StatisticsRegistry::new());
        let dashboard = Arc::new(crate::service::dashboard_registry::DashboardRegistry::new());
        let services = Services::build(
            &repos,
            event_bus.clone(),
            targets.clone(),
            planning.clone(),
            module_activation_repo.clone(),
            route_optimizer,
            repos.start_point_reader.clone(),
            repos.start_point_writer.clone(),
            profile_repo,
            user_repo.clone(),
            settings.auth.enabled,
            settings.plugins.proxy.as_ref().map(|proxy| {
                ProxyPolicy::new(
                    proxy.allowed_service_suffixes.clone(),
                    proxy.allowed_ports.clone(),
                )
            }),
            resource_catalog.clone(),
            capacity_catalog.clone(),
            ability_catalog,
            role_templates,
        );
        if let Err(e) = services.sensor.warn_about_undeclared_abilities().await {
            tracing::warn!(error = %e, "could not check the stored sensor abilities");
        }

        let plugin_auth = PluginAuthenticator(Arc::new(StoredPluginKeys::new(
            repos.plugin_reader.clone(),
            repos.plugin_writer.clone(),
            settings.plugins.enabled,
        )));
        let mut settings_catalog =
            crate::service::module_settings::ModuleSettingsCatalog::default();
        let mut module_access = std::collections::HashMap::new();
        for module in &modules {
            let key = module.key();
            let declaration = module
                .settings(&settings.module_config_for(&key))
                .map_err(|err| std::io::Error::other(err.to_string()))?;
            settings_catalog.insert(key.clone(), declaration);
            module_access.insert(
                key.clone(),
                crate::service::module_access::ModuleAccess::new(
                    key,
                    services.authorization.clone(),
                    module_activation_repo.clone(),
                ),
            );
        }
        let module_settings =
            Arc::new(crate::service::module_settings::ModuleSettingsService::new(
                settings_catalog,
                Arc::new(infra::pg_module_settings::PgModuleSettings::new(
                    pool.clone(),
                    repos.organization_reader.clone(),
                )),
                services.authorization.clone(),
                module_access.clone(),
            ));

        let target_lifecycle = Arc::new(
            crate::service::target_lifecycle::TargetLifecycleService::new(
                services.sensor.clone(),
                services.comment.clone(),
            ),
        );
        let participants = module_kit::lifecycle::ParticipantRegistry::default();
        let filters = module_kit::list::contributed::FilterRegistry::default();
        let sorts = module_kit::list::contributed_sort::SortRegistry::default();
        let mut contributions = ModuleContributions::new(capacity_catalog.clone());
        let mut provided: BTreeMap<ModuleKey, module_kit::provided::ProvidedPorts> =
            BTreeMap::new();
        for index in crate::module::build_order(&modules) {
            let module = &modules[index];
            let key = module.key();
            let inventory_ports = module
                .kind()
                .builds_on()
                .and_then(|inventory| provided.get(inventory))
                .map(|ports| ports.bound_to(&key))
                .unwrap_or_default();
            let access = module_access
                .get(&key)
                .cloned()
                .ok_or_else(|| std::io::Error::other(format!("module {key} has no access")))?;
            let ctx = crate::module::ModuleContext {
                pool: pool.clone(),
                event_bus: event_bus.clone(),
                authorization: services.authorization.clone(),
                organizations: repos.organization_reader.clone(),
                settings: settings_repo.clone(),
                own_settings: module_settings.reader_for(&key),
                access: access.clone(),
                users: user_service.clone(),
                config: settings.module_config_for(&key),
                sensors: services.sensor.clone(),
                plans: services.operation_plan.clone(),
                sensor_readings: repos.sensor_reading_reader.clone(),
                regions: repos.region_reader.clone(),
                targets: target_lifecycle.clone(),
                plugin_auth: plugin_auth.clone(),
                inventory_ports,
                lifecycle: module_kit::lifecycle::ObjectLifecycle::new(
                    target_lifecycle.clone(),
                    module_activation_repo.clone(),
                    participants.clone(),
                    access.key().clone(),
                ),
                filters: filters.clone(),
                sorts: sorts.clone(),
            };
            let runtime = module
                .build(ctx)
                .map_err(|err| std::io::Error::other(err.to_string()))?;
            let ports = contributions
                .absorb(&key, &module.kind(), runtime, module.openapi(), access)
                .map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::InvalidInput, e.to_string())
                })?;
            provided.insert(key.clone(), ports);
        }
        let ModuleContributions {
            capacities: _,
            mounts: module_mounts,
            event_handlers,
            background_tasks,
            sensor_parsers,
            targets: target_catalogs,
            planning: planning_providers,
            statistics: statistics_providers,
            dashboard: dashboard_providers,
            participants: object_participants,
            filters: object_filters,
            sorts: object_sorts,
        } = contributions;
        participants
            .install(object_participants)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        filters
            .install(object_filters)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        sorts
            .install(object_sorts)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        targets
            .install(target_catalogs)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        planning
            .install(planning_providers)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        statistics
            .install(statistics_providers)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        dashboard
            .install(dashboard_providers)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let sensor_parsers = Arc::new(
            crate::service::sensor_parsers::SensorParserRegistry::new(sensor_parsers)
                .map_err(std::io::Error::other)?,
        );
        event_bus
            .install(Arc::new(InMemoryEventBus::new(event_handlers)))
            .map_err(std::io::Error::other)?;
        for task in background_tasks {
            tokio::spawn(task);
        }

        let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
        let (mqtt_state, mqtt_handle) = spawn_mqtt_subscriber(
            &settings,
            services.sensor.clone(),
            sensor_parsers,
            shutdown_rx,
        );
        let (health_reader, readiness_reader) =
            spawn_health_probes(&pool, &settings, probe_http_client.clone(), mqtt_state).await;
        let _update_handle = infra::update_checker::spawn(
            update_checker,
            probe_http_client,
            Duration::from_secs(settings.info.update_check_interval_secs),
        );

        let plugin_proxy_service = settings.plugins.proxy.as_ref().map(|proxy| {
            if proxy.session_ttl_minutes != proxy.effective_session_ttl_minutes() {
                tracing::warn!(
                    configured = proxy.session_ttl_minutes,
                    effective = proxy.effective_session_ttl_minutes(),
                    "plugins.proxy.session_ttl_minutes lies outside 1..={} and is clamped",
                    crate::configuration::MAX_PLUGIN_SESSION_TTL_MINUTES
                );
            }
            Arc::new(PluginProxyService::new(
                repos.plugin_reader.clone(),
                services.plugin_view_tickets.clone(),
                services.authorization.clone(),
                Arc::new(infra::pg_plugin_proxy_session::PgProxySessionStore::new(
                    pool.clone(),
                )),
                Arc::new(infra::plugin_proxy_session::RandomProxySessionFactory),
                ProxyPolicy::new(
                    proxy.allowed_service_suffixes.clone(),
                    proxy.allowed_ports.clone(),
                ),
                chrono::Duration::minutes(i64::from(proxy.effective_session_ttl_minutes())),
            ))
        });

        let app_origins = AppOrigins::from_settings(&settings.cors, &settings.application.base_url);
        let plugin_proxy = match &settings.plugins.proxy {
            Some(proxy) => {
                let hosts = crate::http::plugin_proxy::PluginHosts::for_app(
                    &proxy.public_url,
                    &settings.application.base_url,
                )
                .map_err(|reason| std::io::Error::new(std::io::ErrorKind::InvalidInput, reason))?;
                Some(Arc::new(crate::http::plugin_proxy::PluginProxy::new(
                    hosts,
                    app_origins.frame_ancestors(),
                    proxy.effective_session_ttl_minutes(),
                )))
            }
            None => None,
        };

        let dashboard_service = Arc::new(crate::service::dashboard_service::DashboardService::new(
            dashboard,
            services.sensor.clone(),
            repos.vehicle_reader.clone(),
            repos.start_point_reader.clone(),
            services.authorization.clone(),
            user_service.clone(),
        ));

        let state = Arc::new(AppState {
            region_service: services.region,
            sensor_service: services.sensor,
            vehicle_service: services.vehicle,
            comment_service: services.comment,
            operation_plan_service: services.operation_plan,
            navigation_service: Arc::new(
                crate::service::navigation_service::NavigationService::new(
                    turn_by_turn,
                    repos.vehicle_reader.clone(),
                ),
            ),
            navigation_throttle: Arc::new(
                crate::http::navigation_throttle::NavigationThrottle::new(
                    std::time::Duration::from_secs(2),
                ),
            ),
            operation_execution_service: services.operation_execution,
            user_service,
            info_provider,
            health_reader,
            readiness_reader,
            statistics_reader: repos.statistics,
            statistics,
            dashboard: dashboard_service,
            token_validator,
            feature_flags: FeatureFlags {
                routing_enabled: settings.routing.enabled,
                plugins_enabled: settings.plugins.enabled,
            },
            frontend_config_js: crate::http::render_frontend_config_js(
                &settings.auth,
                &settings.analytics,
            )
            .into(),
            start_point_service: services.start_point,
            organization_service: services.organization,
            role_service: services.role,
            resource_catalog: resource_catalog.clone(),
            capacities: capacity_catalog.clone(),
            authorization_service: services.authorization,
            plugin_auth,
            plugin_reader: repos.plugin_reader,
            plugin_service: services.plugin,
            plugin_sensor_ingest_service: services.plugin_sensor_ingest,
            plugin_view_ticket_service: services.plugin_view_tickets,
            plugin_proxy_service,
            plugin_proxy,
            settings_reader: settings_repo.clone(),
            settings_service,
            module_settings,
            module_activation_service,
            module_activation: module_activation_repo,
            targets,
            planning,
            app_origins,
        });

        let listener = TcpListener::bind(address).await?;
        let port = listener.local_addr()?.port();
        Ok(Self {
            port,
            listener,
            state,
            base_url: settings.application.base_url,
            cors: settings.cors,
            auth_layer,
            oidc_swagger: OidcSwaggerSettings {
                enabled: settings.auth.enabled,
                issuer_url: settings.auth.issuer_url,
                client_id: settings.auth.frontend_client_id,
            },
            request_timeout: Duration::from_secs(settings.application.request_timeout_secs),
            _jwks: jwks,
            shutdown_tx,
            mqtt_handle,
            module_mounts,
            event_bus,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Shared application state — exposed so background tasks (MQTT
    /// ingestor, scheduled jobs) and integration tests can call services
    /// directly without going through HTTP.
    pub fn state(&self) -> Arc<AppState> {
        self.state.clone()
    }

    /// The bus the services and modules publish to, so integration tests can
    /// build a module service whose follow-up events run as in production.
    pub fn event_bus(&self) -> Arc<dyn EventBus> {
        self.event_bus.clone()
    }

    /// Serves HTTP until SIGTERM / ctrl-c, then drains in-flight requests,
    /// signals background tasks to stop, and waits (bounded) for the MQTT
    /// subscriber so an in-flight ingest is not cut off mid-write.
    pub async fn run_until_stopped(self) -> Result<(), std::io::Error> {
        let app = router(
            self.state,
            self.base_url.as_str(),
            &self.cors,
            self.auth_layer,
            &self.oidc_swagger,
            self.request_timeout,
            self.module_mounts,
        );
        tracing::info!("listening on {}", self.listener.local_addr()?);
        axum::serve(self.listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await?;

        let _ = self.shutdown_tx.send(true);
        if let Some(handle) = self.mqtt_handle
            && tokio::time::timeout(Duration::from_secs(10), handle)
                .await
                .is_err()
        {
            tracing::warn!("mqtt subscriber did not stop within 10s; exiting anyway");
        }
        Ok(())
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("ctrl-c handler must install");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM handler must install")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received; draining in-flight requests");
}

pub async fn get_connection_pool(config: &DatabaseSettings) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(config.max_connections)
        .connect_with(config.connection_options())
        .await
}

struct Repositories {
    organization_reader: Arc<dyn domain::organization::OrganizationReader>,
    organization_writer: Arc<dyn domain::organization::OrganizationWriter>,
    role_reader: Arc<dyn domain::role::RoleReader>,
    role_writer: Arc<dyn domain::role::RoleWriter>,
    region_reader: Arc<dyn domain::region::RegionReader>,
    region_writer: Arc<dyn domain::region::RegionWriter>,
    sensor_reader: Arc<dyn domain::sensor::SensorReader>,
    sensor_writer: Arc<dyn domain::sensor::SensorWriter>,
    sensor_reading_reader: Arc<dyn domain::sensor::SensorReadingReader>,
    sensor_reading_writer: Arc<dyn domain::sensor::SensorReadingWriter>,
    sensor_model_reader: Arc<dyn domain::sensor_model::SensorModelReader>,
    vehicle_reader: Arc<dyn domain::vehicle::VehicleReader>,
    vehicle_writer: Arc<dyn domain::vehicle::VehicleWriter>,
    comment_reader: Arc<dyn domain::comment::CommentReader>,
    comment_writer: Arc<dyn domain::comment::CommentWriter>,
    operation_plan_reader: Arc<dyn domain::operation_plan::OperationPlanReader>,
    operation_plan_writer: Arc<dyn domain::operation_plan::OperationPlanWriter>,
    statistics: Arc<dyn StatisticsReader>,
    start_point_reader: Arc<dyn domain::start_point::StartPointReader>,
    start_point_writer: Arc<dyn domain::start_point::StartPointWriter>,
    plugin_reader: Arc<dyn domain::plugin::PluginReader>,
    plugin_writer: Arc<dyn domain::plugin::PluginWriter>,
    plugin_view_tickets: Arc<dyn crate::service::plugin_view_ticket_service::ViewTicketStore>,
}

impl Repositories {
    fn build(
        pool: &PgPool,
        sensor_offline_after: chrono::Duration,
        defect_streak: usize,
        catalog: &Arc<ResourceCatalog>,
        abilities: &AbilityCatalog,
    ) -> Self {
        let organization_repo = Arc::new(PgOrganizationRepository::new(pool.clone()));
        let role_repo = Arc::new(PgRoleRepository::new(pool.clone(), catalog.clone()));
        let region_repo = Arc::new(PgRegionRepository::new(pool.clone()));
        let sensor_repo = Arc::new(PgSensorRepository::new(
            pool.clone(),
            sensor_offline_after,
            defect_streak,
            abilities,
        ));
        let vehicle_repo = Arc::new(PgVehicleRepository::new(pool.clone()));
        let comment_repo = Arc::new(PgCommentRepository::new(pool.clone()));
        let operation_plan_repo = Arc::new(PgOperationPlanRepository::new(pool.clone()));
        let start_point_repo = Arc::new(PgStartPointRepository::new(pool.clone()));
        let plugin_repo = Arc::new(PgPluginRepository::new(pool.clone(), catalog.clone()));

        Self {
            organization_reader: organization_repo.clone(),
            organization_writer: organization_repo,
            role_reader: role_repo.clone(),
            role_writer: role_repo,
            region_reader: region_repo.clone(),
            region_writer: region_repo,
            sensor_reader: sensor_repo.clone(),
            sensor_writer: sensor_repo.clone(),
            sensor_reading_reader: sensor_repo.clone(),
            sensor_reading_writer: sensor_repo,
            sensor_model_reader: Arc::new(PgSensorModelRepository::new(pool.clone())),
            vehicle_reader: vehicle_repo.clone(),
            vehicle_writer: vehicle_repo,
            comment_reader: comment_repo.clone(),
            comment_writer: comment_repo,
            operation_plan_reader: operation_plan_repo.clone(),
            operation_plan_writer: operation_plan_repo,
            statistics: Arc::new(PgStatisticsRepo::new(pool.clone())),
            start_point_reader: start_point_repo.clone(),
            start_point_writer: start_point_repo,
            plugin_reader: plugin_repo.clone(),
            plugin_writer: plugin_repo,
            plugin_view_tickets: Arc::new(
                crate::infra::pg_plugin_view_ticket::PgViewTicketStore::new(pool.clone()),
            ),
        }
    }
}

struct Services {
    region: Arc<RegionService>,
    sensor: Arc<SensorService>,
    vehicle: Arc<VehicleService>,
    comment: Arc<CommentService>,
    operation_plan: Arc<OperationPlanService>,
    operation_execution: Arc<OperationExecutionService>,
    start_point: Arc<StartPointService>,
    organization: Arc<OrganizationService>,
    role: Arc<RoleService>,
    authorization: Arc<AuthorizationService>,
    plugin: Arc<PluginService>,
    plugin_sensor_ingest: Arc<PluginSensorIngestService>,
    plugin_view_tickets: Arc<PluginViewTicketService>,
}

impl Services {
    #[allow(clippy::too_many_arguments)]
    fn build(
        repos: &Repositories,
        event_bus: Arc<dyn EventBus>,
        targets: Arc<crate::service::targets::TargetRegistry>,
        planning: Arc<PlanningRegistry>,
        module_activation: Arc<dyn domain::module::ModuleActivationReader>,
        route_optimizer: Option<Arc<dyn domain::routing::RouteOptimizer>>,
        start_point_reader: Arc<dyn domain::start_point::StartPointReader>,
        start_point_writer: Arc<dyn domain::start_point::StartPointWriter>,
        profile_reader: Arc<dyn domain::user::UserProfileReader>,
        user_repo: Arc<dyn domain::user::UserRepository>,
        auth_enabled: bool,
        proxy_policy: Option<ProxyPolicy>,
        resource_catalog: Arc<ResourceCatalog>,
        capacities: Arc<CapacityCatalog>,
        abilities: Arc<AbilityCatalog>,
        role_templates: Arc<RoleTemplateCatalog>,
    ) -> Self {
        let authorization = Arc::new(AuthorizationService::new(
            repos.organization_reader.clone(),
            repos.role_reader.clone(),
            auth_enabled,
        ));
        let plugin = Arc::new(PluginService::new(
            repos.plugin_reader.clone(),
            repos.plugin_writer.clone(),
            authorization.clone(),
            Arc::new(crate::infra::plugin_key::RandomPluginKeyFactory),
            proxy_policy,
            resource_catalog.clone(),
        ));
        let sensor = Arc::new(SensorService::new(
            repos.sensor_reader.clone(),
            repos.sensor_writer.clone(),
            repos.sensor_reading_reader.clone(),
            repos.sensor_reading_writer.clone(),
            repos.sensor_model_reader.clone(),
            abilities,
            targets.clone(),
            module_activation.clone(),
            event_bus.clone(),
        ));
        let operation_plan = Arc::new(OperationPlanService::new(
            repos.operation_plan_reader.clone(),
            repos.operation_plan_writer.clone(),
            repos.vehicle_reader.clone(),
            event_bus.clone(),
            route_optimizer,
            start_point_reader.clone(),
            repos.comment_writer.clone(),
            planning,
            module_activation.clone(),
            repos.organization_reader.clone(),
            capacities.clone(),
        ));
        let plugin_sensor_ingest = Arc::new(PluginSensorIngestService::new(
            sensor.clone(),
            authorization.clone(),
        ));
        Self {
            region: Arc::new(RegionService::new(
                repos.region_reader.clone(),
                repos.region_writer.clone(),
            )),
            sensor,
            vehicle: Arc::new(VehicleService::new(
                repos.vehicle_reader.clone(),
                repos.vehicle_writer.clone(),
                capacities.clone(),
            )),
            comment: Arc::new(CommentService::new(
                repos.comment_reader.clone(),
                repos.comment_writer.clone(),
                targets.clone(),
                module_activation.clone(),
            )),
            operation_execution: Arc::new(OperationExecutionService::new(
                repos.operation_plan_reader.clone(),
                repos.operation_plan_writer.clone(),
                event_bus.clone(),
            )),
            operation_plan,
            start_point: Arc::new(StartPointService::new(
                start_point_reader.clone(),
                start_point_writer,
                capacities,
            )),
            organization: Arc::new(OrganizationService::new(
                repos.organization_reader.clone(),
                repos.organization_writer.clone(),
                repos.role_reader.clone(),
                profile_reader.clone(),
                user_repo,
                event_bus.clone(),
                role_templates.clone(),
            )),
            role: Arc::new(RoleService::new(
                repos.role_reader.clone(),
                repos.role_writer.clone(),
                profile_reader,
                event_bus,
                role_templates,
            )),
            authorization,
            plugin,
            plugin_sensor_ingest,
            plugin_view_tickets: Arc::new(PluginViewTicketService::new(
                repos.plugin_view_tickets.clone(),
                Arc::new(crate::infra::plugin_view_ticket::RandomViewTicketFactory),
            )),
        }
    }
}

/// Turns the instance's configured values into the floor every resolution
/// starts from. A value outside the domain's range is a broken deployment,
/// not a request, so the boot fails with the offending field named rather
/// than panicking on the way up or surfacing on the first read.
fn instance_defaults(
    settings: &Settings,
) -> Result<domain::settings::InstanceDefaults, std::io::Error> {
    use domain::settings::{
        DefectStreak, InstanceDefaults, MapBounds, MapView, SensorOfflineAfter, ZoomLevel,
    };
    use domain::shared::{coordinates::Coordinate, geo::BoundingBox};

    let [lat, lng] = settings.map.center;
    let [sw_lat, sw_lng, ne_lat, ne_lng] = settings.map.bbox;

    let rejected = |err: domain::shared::error::ValidationError| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("invalid configuration: {err}"),
        )
    };

    Ok(InstanceDefaults {
        sensor_offline_after: SensorOfflineAfter::new(
            i64::try_from(settings.sensor.offline_after_secs).unwrap_or(i64::MAX),
        )
        .map_err(rejected)?,
        defect_streak: DefectStreak::new(
            i32::try_from(settings.sensor.defect_streak).unwrap_or(i32::MAX),
        )
        .map_err(rejected)?,
        map_view: MapView::new(
            Coordinate::new(lat, lng).map_err(rejected)?,
            Some(
                MapBounds::new(
                    BoundingBox::try_new(sw_lat, sw_lng, ne_lat, ne_lng).map_err(rejected)?,
                    ZoomLevel::new(settings.map.min_zoom).map_err(rejected)?,
                    ZoomLevel::new(settings.map.max_zoom).map_err(rejected)?,
                )
                .map_err(rejected)?,
            ),
        )
        .map_err(rejected)?,
    })
}

fn build_http_client(timeout: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .expect("reqwest client must build")
}

fn spawn_mqtt_subscriber(
    settings: &Settings,
    sensor_service: Arc<SensorService>,
    parsers: Arc<crate::service::sensor_parsers::SensorParserRegistry>,
    shutdown: tokio::sync::watch::Receiver<bool>,
) -> (Arc<MqttHealthState>, Option<tokio::task::JoinHandle<()>>) {
    match infra::mqtt::spawn(settings.mqtt.clone(), sensor_service, parsers, shutdown) {
        Ok((state, handle)) => (state, handle),
        Err(e) => {
            tracing::error!(error = %e, "mqtt subscriber not started");
            (Arc::new(MqttHealthState::default()), None)
        }
    }
}

async fn spawn_health_probes(
    pool: &PgPool,
    settings: &Settings,
    probe_http_client: reqwest::Client,
    mqtt_state: Arc<MqttHealthState>,
) -> (Arc<dyn HealthSnapshotReader>, Arc<dyn ReadinessReader>) {
    let pg_probe: Arc<dyn HealthProbe> = Arc::new(PgProbe::new(pool.clone()));
    let readiness: Arc<dyn ReadinessReader> =
        Arc::new(DefaultReadiness::new(vec![pg_probe.clone()]));

    let probes: Vec<Arc<dyn HealthProbe>> = vec![
        pg_probe,
        Arc::new(KeycloakProbe::new(
            settings.auth.enabled,
            Some(&settings.auth.issuer_url),
            probe_http_client,
            Duration::from_secs(settings.info.health_probe_timeout_secs),
        )),
        Arc::new(MqttProbe::new(settings.mqtt.enabled, mqtt_state)),
        Arc::new(FeatureProbe::new(
            ServiceName::Routing,
            settings.routing.enabled,
        )),
        Arc::new(FeatureProbe::new(
            ServiceName::Plugins,
            settings.plugins.enabled,
        )),
    ];
    let (coordinator, _handle) = spawn_health(
        probes,
        Duration::from_secs(settings.info.health_check_interval_secs),
    )
    .await;
    (coordinator, readiness)
}

/// The root organization's switch where it stored none of its own:
/// `modules.<key>.default_enabled` from the config, else the module's own.
/// Tenants do not inherit it.
fn registered_modules(
    modules: &[Box<dyn Module>],
    configured: &BTreeMap<String, ModuleSettings>,
) -> BTreeMap<ModuleKey, domain::module::RegisteredModule> {
    modules
        .iter()
        .map(|module| {
            let key = module.key();
            let default = configured
                .get(key.as_str())
                .and_then(|m| m.default_enabled)
                .unwrap_or(module.default_enabled());
            let registered = domain::module::RegisteredModule {
                default_enabled: default,
                kind: module.kind(),
            };
            (key, registered)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use module_kit::module::{ModuleBuildError, ModuleContext, ModuleRuntime};

    struct Fake {
        key: &'static str,
        default_enabled: bool,
    }

    impl Module for Fake {
        fn kind(&self) -> domain::module::ModuleKind {
            domain::module::ModuleKind::Task { builds_on: None }
        }
        fn key(&self) -> ModuleKey {
            ModuleKey::new(self.key).unwrap()
        }
        fn default_enabled(&self) -> bool {
            self.default_enabled
        }
        fn openapi(&self) -> utoipa::openapi::OpenApi {
            utoipa::openapi::OpenApiBuilder::new().build()
        }
        fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
            unreachable!("activation defaults never build a module")
        }
    }

    fn modules() -> Vec<Box<dyn Module>> {
        vec![
            Box::new(Fake {
                key: "on",
                default_enabled: true,
            }),
            Box::new(Fake {
                key: "off",
                default_enabled: false,
            }),
        ]
    }

    fn section(default_enabled: Option<bool>) -> ModuleSettings {
        ModuleSettings {
            default_enabled,
            extra: Default::default(),
        }
    }

    fn resolved(configured: BTreeMap<String, ModuleSettings>) -> Vec<(String, bool)> {
        registered_modules(&modules(), &configured)
            .into_iter()
            .map(|(key, module)| (key.to_string(), module.default_enabled))
            .collect()
    }

    #[test]
    fn without_a_config_section_the_module_decides() {
        assert_eq!(
            resolved(BTreeMap::new()),
            [("off".into(), false), ("on".into(), true)]
        );
    }

    #[test]
    fn a_section_without_default_enabled_keeps_the_module_default() {
        let configured = BTreeMap::from([
            ("on".to_string(), section(None)),
            ("off".to_string(), section(None)),
        ]);
        assert_eq!(
            resolved(configured),
            [("off".into(), false), ("on".into(), true)]
        );
    }

    #[test]
    fn the_config_overrides_the_module_default_both_ways() {
        let configured = BTreeMap::from([
            ("on".to_string(), section(Some(false))),
            ("off".to_string(), section(Some(true))),
        ]);
        assert_eq!(
            resolved(configured),
            [("off".into(), true), ("on".into(), false)]
        );
    }
}
