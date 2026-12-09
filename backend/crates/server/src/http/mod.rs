use std::sync::Arc;
use std::time::Duration;

use axum::{Router, http::HeaderValue};
use tower_http::{
    catch_panic::CatchPanicLayer,
    cors::{Any, CorsLayer},
    request_id::{PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnFailure, TraceLayer},
};
use utoipa::OpenApi;
use utoipa::openapi::Server;
use utoipa::openapi::security::{
    AuthorizationCode, Flow, OAuth2, Scopes, SecurityRequirement, SecurityScheme,
};
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::{SwaggerUi, oauth};

use crate::{
    configuration::{AnalyticsSettings, AuthSettings, CorsSettings},
    http::{
        auth::{AuthLayer, validator::TokenValidator},
        tracing::{MakeRequestUuid, REQUEST_ID_HEADER, make_span, on_response},
    },
    service::{
        authorization::AuthorizationService, comment_service::CommentService,
        operation_execution_service::OperationExecutionService,
        operation_plan_service::OperationPlanService, organization_service::OrganizationService,
        planning::PlanningRegistry, plugin_sensor_ingest_service::PluginSensorIngestService,
        plugin_service::PluginService, plugin_view_ticket_service::PluginViewTicketService,
        region_service::RegionService, role_service::RoleService, sensor_service::SensorService,
        settings_service::SettingsService, start_point_service::StartPointService,
        user_service::UserService, vehicle_service::VehicleService,
    },
};
use domain::info::{HealthSnapshotReader, ReadinessReader, StatisticsReader, SystemInfoProvider};
use domain::module::ModuleKey;

pub mod auth;
pub mod extractors;
pub mod health;
pub mod module_guard;
pub mod navigation_throttle;
pub mod plugin_proxy;
mod tracing;
pub mod v1;

#[derive(Debug, Clone, Copy)]
pub struct FeatureFlags {
    pub routing_enabled: bool,
    pub plugins_enabled: bool,
}

/// OIDC parameters Swagger UI needs to run the PKCE login flow against
/// Keycloak. Secret-free by design — the browser uses the public client.
#[derive(Debug, Clone)]
pub struct OidcSwaggerSettings {
    pub enabled: bool,
    pub issuer_url: String,
    pub client_id: String,
}

/// Origins the app's own frontend (and API) are served from, so an
/// `external` plugin frontend target can be rejected when it points back at
/// the app itself — see `PluginFrontendDto::into_domain`. A wildcard in
/// `cors.allowed_origins` cannot discriminate a specific origin, so it is
/// skipped in favor of `base_url` alone rather than treated as "reject
/// everything".
#[derive(Debug, Clone)]
pub struct AppOrigins {
    origins: Vec<url::Origin>,
}

impl AppOrigins {
    pub fn from_settings(cors: &CorsSettings, base_url: &url::Url) -> Self {
        let mut origins = vec![base_url.origin()];
        if !cors.allowed_origins.iter().any(|o| o == "*") {
            origins.extend(
                cors.allowed_origins
                    .iter()
                    .filter_map(|o| url::Url::parse(o).ok())
                    .map(|u| u.origin()),
            );
        }
        Self { origins }
    }

    pub fn contains(&self, url: &url::Url) -> bool {
        self.origins.iter().any(|o| *o == url.origin())
    }

    pub fn frame_ancestors(&self) -> String {
        self.origins
            .iter()
            .map(url::Origin::ascii_serialization)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

pub struct AppState {
    pub region_service: Arc<RegionService>,
    pub sensor_service: Arc<SensorService>,
    pub vehicle_service: Arc<VehicleService>,
    pub comment_service: Arc<CommentService>,
    pub operation_plan_service: Arc<OperationPlanService>,
    pub navigation_service: Arc<crate::service::navigation_service::NavigationService>,
    pub navigation_throttle: Arc<navigation_throttle::NavigationThrottle>,
    pub operation_execution_service: Arc<OperationExecutionService>,
    pub user_service: Arc<UserService>,
    pub info_provider: Arc<dyn SystemInfoProvider>,
    pub health_reader: Arc<dyn HealthSnapshotReader>,
    pub readiness_reader: Arc<dyn ReadinessReader>,
    pub statistics_reader: Arc<dyn StatisticsReader>,
    pub statistics: Arc<crate::service::statistics_registry::StatisticsRegistry>,
    pub dashboard: Arc<crate::service::dashboard_service::DashboardService>,
    pub token_validator: Arc<TokenValidator>,
    pub feature_flags: FeatureFlags,
    pub frontend_config_js: std::sync::Arc<str>,
    pub start_point_service: Arc<StartPointService>,
    pub organization_service: Arc<OrganizationService>,
    pub role_service: Arc<RoleService>,
    pub resource_catalog: Arc<domain::authorization::ResourceCatalog>,
    pub authorization_service: Arc<AuthorizationService>,
    pub plugin_reader: Arc<dyn domain::plugin::PluginReader>,
    pub plugin_auth: extractors::PluginAuthenticator,
    pub plugin_service: Arc<PluginService>,
    pub plugin_sensor_ingest_service: Arc<PluginSensorIngestService>,
    pub plugin_view_ticket_service: Arc<PluginViewTicketService>,
    /// `None` when `plugins.proxy` is not configured.
    pub plugin_proxy_service: Option<Arc<crate::service::plugin_proxy_service::PluginProxyService>>,
    pub plugin_proxy: Option<Arc<plugin_proxy::PluginProxy>>,
    /// No handler reads this: it exposes the port so the integration tests can
    /// drive resolution directly instead of through the HTTP surface.
    pub settings_reader: Arc<dyn domain::settings::SettingsReader>,
    pub settings_service: Arc<SettingsService>,
    pub module_settings: Arc<crate::service::module_settings::ModuleSettingsService>,
    pub module_activation_service:
        Arc<crate::service::module_activation_service::ModuleActivationService>,
    pub module_activation: Arc<dyn domain::module::ModuleActivationReader>,
    pub targets: Arc<crate::service::targets::TargetRegistry>,
    pub capacities: Arc<domain::capacity::CapacityCatalog>,
    pub planning: Arc<PlanningRegistry>,
    pub app_origins: AppOrigins,
}

impl AsRef<extractors::PluginAuthenticator> for AppState {
    fn as_ref(&self) -> &extractors::PluginAuthenticator {
        &self.plugin_auth
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Green Ecolution API",
        description = "REST API of Green Ecolution, a platform for municipal maintenance operations. \
            It manages organizations and tenants, permissions, sensors, vehicles and operation plans; \
            feature modules add their own resources.",
        contact(name = "Green Ecolution", url = "https://green-ecolution.de"),
        license(name = "AGPL-3.0", identifier = "AGPL-3.0-or-later"),
    ),
    tags(
        (name = "Regions", description = "Manage geographic regions used to group the objects modules place on the map. Regions define administrative boundaries."),
        (name = "Vehicles", description = "Manage vehicles (transporters and trailers) including their capacities, dimensions, and availability status. Vehicles can be archived when decommissioned."),
        (name = "Sensors", description = "Access LoRaWAN sensor data. Sensors are attached to module objects and provide real-time environmental readings."),
        (name = "Plans", description = "Create and manage a module's operation plans that combine stops, vehicles, and optimized routes. Plans track status from planning through execution."),
        (name = "Dashboard", description = "Figures, attention list and object totals of the start page, assembled from the core and the active modules."),
        (name = "Info", description = "Application metadata including version information, server status, map configuration, service health, and data statistics."),
        (name = "Users", description = "User registration and role management. Authentication is handled directly against Keycloak."),
        (name = "Plugins", description = "Plugin installation and lifecycle management, plus the ingest surface external plugins authenticate against with their API key to push data."),
        (name = "Routing", description = "Routing configuration and start point management. Exposes the named depot locations available for route optimization."),
        (name = "Organizations", description = "Manage the organization tree used for RBAC scoping and multi-tenancy."),
        (name = "Roles", description = "Manage roles (named permission sets) and their assignment to users."),
        (name = "Comments", description = "Free-text comments on module objects and plans. Reading follows the parent resource's read permission, writing its update permission."),
        (name = "Modules", description = "Feature modules and their activation per organization"),
        (name = "Settings", description = "Per-organization operational defaults — sensor thresholds and the map viewport — resolved along the organization tree."),
    ),
)]
struct ApiDoc;

pub fn render_frontend_config_js(auth: &AuthSettings, analytics: &AnalyticsSettings) -> String {
    let mut env = serde_json::json!({
        "VITE_AUTH_BYPASS": (!auth.enabled).to_string(),
        "VITE_OIDC_AUTHORITY": auth.issuer_url,
        "VITE_OIDC_CLIENT_ID": auth.frontend_client_id,
    });

    // Absent rather than empty when analytics is off: the frontend loads the
    // script only for a key that is actually there.
    if let (Some(map), Some(src)) = (env.as_object_mut(), analytics.script_src()) {
        map.insert("VITE_ANALYTICS_SCRIPT_URL".to_string(), src.into());
    }

    format!("window._env_ = {env};\n")
}

async fn frontend_config_js(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        state.frontend_config_js.to_string(),
    )
}

/// Nests the module docs the way [`v1::router`] nests their routes, so a root
/// path documents as `/api/v1/<key>` in the dump just as in the served spec.
pub fn openapi_doc(
    base_url: &str,
    module_docs: Vec<(ModuleKey, utoipa::openapi::OpenApi)>,
) -> utoipa::openapi::OpenApi {
    let modules = module_docs
        .into_iter()
        .fold(OpenApiRouter::new(), |router, (key, doc)| {
            router.nest(&format!("/{key}"), OpenApiRouter::with_openapi(doc))
        });
    let (_, mut api) = OpenApiRouter::<Arc<AppState>>::with_openapi(ApiDoc::openapi())
        .nest("/api", health::routes())
        .nest(
            "/api/v1",
            v1::public_router()
                .merge(v1::protected_router())
                .merge(modules),
        )
        .split_for_parts();

    rewrite_paths_for_client(&mut api, base_url);
    api
}

/// Appends the module tags in module order, as `OpenApiRouter::nest` and
/// `merge` collect them in [`openapi_doc`], so the served spec and the dumped
/// one agree.
fn append_module_tags(
    api: &mut utoipa::openapi::OpenApi,
    module_docs: Vec<utoipa::openapi::OpenApi>,
) {
    let tags = api.tags.get_or_insert_with(Vec::new);
    for tag in module_docs.into_iter().filter_map(|doc| doc.tags).flatten() {
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    }
}

pub fn router(
    state: Arc<AppState>,
    base_url: &str,
    cors: &CorsSettings,
    auth_layer: AuthLayer,
    oidc: &OidcSwaggerSettings,
    request_timeout: Duration,
    modules: Vec<crate::module::ModuleMount>,
) -> Router {
    let (module_routes, module_docs): (Vec<_>, Vec<_>) = modules
        .into_iter()
        .map(|module| ((module.key, module.access, module.routes), module.openapi))
        .unzip();
    let (router, mut api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/api", health::routes())
        // v1 already carries its state; `with_state(())` only adapts the
        // router type to the outer one.
        .nest(
            "/api/v1",
            v1::router(state.clone(), auth_layer, module_routes).with_state(()),
        )
        .split_for_parts();

    append_module_tags(&mut api, module_docs);
    rewrite_paths_for_client(&mut api, base_url);

    let router = router
        .route("/api/config.js", axum::routing::get(frontend_config_js))
        .merge(swagger_ui(api, oidc))
        // Without these, an unknown route and a wrong method answer with an
        // empty body, which a client that parses every response as JSON reads
        // as a parse failure rather than as the 404/405 it is.
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            plugin_proxy::dispatch,
        ));

    let plugin_hosts = state
        .plugin_proxy
        .as_ref()
        .map(|proxy| proxy.hosts().clone());
    apply_middleware(router, cors, request_timeout, plugin_hosts).with_state(state)
}

/// The outer middleware stack, innermost layer first. Kept separate from
/// [`router`] so the cross-cutting behaviour can be exercised against a toy
/// router instead of the whole application.
fn apply_middleware<S>(
    router: Router<S>,
    cors: &CorsSettings,
    request_timeout: Duration,
    plugin_hosts: Option<plugin_proxy::PluginHosts>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(make_span)
        .on_response(on_response)
        .on_failure(DefaultOnFailure::new().level(::tracing::Level::ERROR));

    router
        .layer(axum::middleware::from_fn_with_state(
            request_timeout,
            enforce_timeout,
        ))
        .layer(CatchPanicLayer::custom(panic_response))
        .layer(axum::middleware::from_fn_with_state(
            Arc::new(HostAwareCors {
                layer: cors_layer(cors),
                plugin_hosts,
            }),
            host_aware_cors,
        ))
        .layer(PropagateRequestIdLayer::new(REQUEST_ID_HEADER))
        .layer(trace_layer)
        .layer(SetRequestIdLayer::new(REQUEST_ID_HEADER, MakeRequestUuid))
}

/// A panic would otherwise travel up as a dropped connection: the client sees
/// a transport error instead of a 500 and the trace span records no status.
fn panic_response(panic: Box<dyn std::any::Any + Send + 'static>) -> axum::response::Response {
    let detail = panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or("unknown panic payload");
    ::tracing::error!(panic = detail, kind = "panic", "request handler panicked");

    v1::error::coded_error_response(
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        "internal server error",
        "request.panic",
    )
}

/// Bounds how long a request may occupy a connection when a downstream
/// dependency stalls. Written by hand rather than with `tower_http`'s timeout
/// layer, whose 408 carries an empty body — clients parse every response as
/// JSON.
async fn enforce_timeout(
    axum::extract::State(timeout): axum::extract::State<Duration>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    match tokio::time::timeout(timeout, next.run(request)).await {
        Ok(response) => response,
        Err(_) => {
            ::tracing::warn!(
                timeout_secs = timeout.as_secs_f64(),
                kind = "timeout",
                "request exceeded the configured timeout"
            );
            v1::error::coded_error_response(
                axum::http::StatusCode::REQUEST_TIMEOUT,
                "request timed out",
                "request.timeout",
            )
        }
    }
}

async fn route_not_found() -> axum::response::Response {
    v1::error::coded_error_response(
        axum::http::StatusCode::NOT_FOUND,
        "no such endpoint",
        "request.unknown_endpoint",
    )
}

async fn method_not_allowed() -> axum::response::Response {
    v1::error::coded_error_response(
        axum::http::StatusCode::METHOD_NOT_ALLOWED,
        "method not allowed for this endpoint",
        "request.method_not_allowed",
    )
}

const OIDC_SECURITY_SCHEME: &str = "keycloak";

/// Builds the Swagger UI, adding an OAuth2 authorization-code security scheme
/// plus a global requirement so every endpoint offers login and sends the
/// bearer token. Skipped entirely when auth is disabled (demo bypass).
///
/// We pin the explicit authorization-code flow (not an OpenID Connect discovery
/// scheme) so Swagger only ever offers PKCE login. A discovery scheme would let
/// Swagger present Keycloak's `password` grant, which the public frontend client
/// rejects (Direct Access Grants disabled → 400 unauthorized_client).
fn swagger_ui(mut api: utoipa::openapi::OpenApi, oidc: &OidcSwaggerSettings) -> SwaggerUi {
    if !oidc.enabled {
        return SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api);
    }

    let issuer = oidc.issuer_url.trim_end_matches('/');
    let scheme = SecurityScheme::OAuth2(OAuth2::new([Flow::AuthorizationCode(
        AuthorizationCode::new(
            format!("{issuer}/protocol/openid-connect/auth"),
            format!("{issuer}/protocol/openid-connect/token"),
            Scopes::from_iter([
                ("openid", "OpenID Connect"),
                ("profile", "User profile"),
                ("email", "User email"),
            ]),
        ),
    )]));
    let components = api.components.get_or_insert_with(Default::default);
    components.add_security_scheme(OIDC_SECURITY_SCHEME, scheme);
    api.security = Some(vec![SecurityRequirement::new(
        OIDC_SECURITY_SCHEME,
        Vec::<String>::new(),
    )]);

    SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", api)
        .oauth(
            oauth::Config::new()
                .client_id(&oidc.client_id)
                .use_pkce_with_authorization_code_grant(true)
                .scopes(vec![
                    "openid".to_owned(),
                    "profile".to_owned(),
                    "email".to_owned(),
                ]),
        )
}

fn rewrite_paths_for_client(api: &mut utoipa::openapi::OpenApi, base_url: &str) {
    let rewritten: utoipa::openapi::path::PathsMap<_, _> = std::mem::take(&mut api.paths.paths)
        .into_iter()
        .map(|(key, item)| {
            let new_key = key.strip_prefix("/api").map(String::from).unwrap_or(key);
            (new_key, item)
        })
        .collect();
    api.paths.paths = rewritten;

    let server_url = format!("{}/api", base_url.trim_end_matches('/'));
    api.servers = Some(vec![Server::new(server_url)]);
}

/// The app's CORS policy belongs to the app's own host. A plugin host answers
/// with the plugin's headers, and the layer would otherwise swallow its
/// preflights and overwrite its `Access-Control-*` headers.
struct HostAwareCors {
    layer: CorsLayer,
    plugin_hosts: Option<plugin_proxy::PluginHosts>,
}

async fn host_aware_cors(
    axum::extract::State(cors): axum::extract::State<Arc<HostAwareCors>>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let on_plugin_host = cors.plugin_hosts.as_ref().is_some_and(|hosts| {
        plugin_proxy::request_host(&request).is_some_and(|host| hosts.slug_of(host).is_some())
    });
    if on_plugin_host {
        return next.run(request).await;
    }
    use tower::{Layer, ServiceExt};
    match cors.layer.clone().layer(next).oneshot(request).await {
        Ok(response) => response.map(axum::body::Body::new),
        Err(never) => match never {},
    }
}

fn cors_layer(config: &CorsSettings) -> CorsLayer {
    if config.allowed_origins.iter().any(|o| o == "*") {
        return CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);
    }

    let origins: Vec<HeaderValue> = config
        .allowed_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o).ok())
        .collect();

    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods(Any)
        .allow_headers(Any)
}

#[cfg(test)]
mod frontend_config_tests {
    use super::*;
    use secrecy::SecretString;

    fn auth() -> AuthSettings {
        AuthSettings {
            enabled: true,
            issuer_url: "http://localhost/realms/green-ecolution".into(),
            frontend_client_id: "frontend".into(),
            backend_client_id: "backend".into(),
            backend_client_secret: SecretString::from("secret".to_string()),
            jwks_refresh_interval_secs: 3600,
            jwks_refresh_timeout_secs: 5,
            default_redirect_url: "http://localhost/cb".into(),
            expected_audience: None,
        }
    }

    fn rendered_env(analytics: &AnalyticsSettings) -> serde_json::Value {
        let js = render_frontend_config_js(&auth(), analytics);
        let json = js
            .trim_end()
            .trim_end_matches(';')
            .trim_start_matches("window._env_ = ");
        serde_json::from_str(json).expect("config.js must carry a JSON object")
    }

    #[test]
    fn analytics_off_leaves_the_script_url_out_entirely() {
        let env = rendered_env(&AnalyticsSettings::default());

        assert!(env.get("VITE_ANALYTICS_SCRIPT_URL").is_none());
        assert_eq!(env["VITE_OIDC_CLIENT_ID"], "frontend");
    }

    #[test]
    fn analytics_on_exposes_the_script_url_with_the_tenant_id() {
        let env = rendered_env(&AnalyticsSettings {
            enabled: true,
            script_url: "https://analytics.progeek.de/a.js".into(),
            tenant_id: "tenant-42".into(),
        });

        assert_eq!(
            env["VITE_ANALYTICS_SCRIPT_URL"],
            "https://analytics.progeek.de/a.js?id=tenant-42"
        );
    }
}

#[cfg(test)]
mod middleware_tests {
    use super::*;
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
        routing::get,
    };
    use tower::ServiceExt;

    fn permissive_cors() -> CorsSettings {
        CorsSettings {
            allowed_origins: vec!["*".to_string()],
        }
    }

    async fn body_json(response: axum::response::Response) -> serde_json::Value {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        serde_json::from_slice(&bytes).expect("every response must parse as JSON")
    }

    /// Without a catch-panic layer axum drops the connection, which a client
    /// sees as a transport error rather than as the 500 it is — and the trace
    /// span never records a status.
    async fn boom() -> &'static str {
        panic!("handler exploded")
    }

    #[tokio::test]
    async fn a_panicking_handler_answers_with_a_json_500() {
        let app = apply_middleware(
            Router::new().route("/boom", get(boom)),
            &permissive_cors(),
            Duration::from_secs(30),
            None,
        );

        let response = app
            .oneshot(Request::builder().uri("/boom").body(Body::empty()).unwrap())
            .await
            .expect("the panic must not tear down the connection");

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = body_json(response).await;
        assert_eq!(body["code"], "request.panic");
    }

    #[tokio::test]
    async fn a_panic_response_on_the_api_host_carries_cors_headers() {
        let app = apply_middleware(
            Router::new().route("/boom", get(boom)),
            &permissive_cors(),
            Duration::from_secs(30),
            None,
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/boom")
                    .header("origin", "https://app.example.org")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(response.headers()["access-control-allow-origin"], "*");
    }

    #[tokio::test]
    async fn a_plugin_host_is_left_out_of_the_apps_cors() {
        let hosts =
            plugin_proxy::PluginHosts::from_public_url(&"http://plugins.test".parse().unwrap());
        let app = apply_middleware(
            Router::new().route("/x", get(|| async { "ok" })),
            &permissive_cors(),
            Duration::from_secs(30),
            hosts,
        );
        let request = |host: &str| {
            Request::builder()
                .uri("/x")
                .header("host", host)
                .header("origin", "https://app.example.org")
                .body(Body::empty())
                .unwrap()
        };

        let plugin = app
            .clone()
            .oneshot(request("acme.plugins.test"))
            .await
            .unwrap();
        let api = app.oneshot(request("api.example.org")).await.unwrap();

        assert!(
            plugin
                .headers()
                .get("access-control-allow-origin")
                .is_none()
        );
        assert_eq!(api.headers()["access-control-allow-origin"], "*");
    }

    #[tokio::test]
    async fn a_request_outliving_the_timeout_answers_with_json() {
        let app = apply_middleware(
            Router::new().route(
                "/slow",
                get(|| async {
                    tokio::time::sleep(Duration::from_secs(30)).await;
                    "never"
                }),
            ),
            &permissive_cors(),
            Duration::from_millis(50),
            None,
        );

        let response = app
            .oneshot(Request::builder().uri("/slow").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::REQUEST_TIMEOUT);
        let body = body_json(response).await;
        assert_eq!(body["code"], "request.timeout");
    }

    #[tokio::test]
    async fn a_handler_within_the_timeout_is_untouched() {
        let app = apply_middleware(
            Router::new().route("/fast", get(|| async { "ok" })),
            &permissive_cors(),
            Duration::from_secs(30),
            None,
        );

        let response = app
            .oneshot(Request::builder().uri("/fast").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}

#[cfg(test)]
mod app_origins_tests {
    use super::*;

    #[test]
    fn frame_ancestors_lists_every_app_origin() {
        let cors = CorsSettings {
            allowed_origins: vec!["https://app.example.org".into()],
        };
        let origins =
            AppOrigins::from_settings(&cors, &url::Url::parse("https://api.example.org").unwrap());
        assert_eq!(
            origins.frame_ancestors(),
            "https://api.example.org https://app.example.org"
        );
    }
}
