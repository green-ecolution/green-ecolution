use std::sync::Arc;

use axum::middleware;
use domain::module::ModuleKey;
use utoipa_axum::router::OpenApiRouter;

use crate::{
    http::{AppState, auth::AuthLayer},
    service::module_access::ModuleAccess,
};

pub mod comment;
pub mod dashboard;
pub mod dto;
pub mod error;
pub mod gpx;
pub mod info;
pub mod itinerary;
pub mod module;
pub mod module_settings;
pub mod my_plans;
pub mod navigation;
pub mod organization;
pub(crate) use module_kit::http::pagination;
pub mod plan;
pub mod plan_execution;
pub mod plugin;
pub mod region;
pub mod role;
pub mod routing;
pub mod scope;
pub mod sensor;
pub mod settings;
pub mod target_comment;
pub mod user;
pub mod vehicle;

pub fn public_router() -> OpenApiRouter<Arc<AppState>> {
    OpenApiRouter::new()
        .merge(info::public_routes())
        .merge(plugin::ingest_routes())
}

pub fn protected_router() -> OpenApiRouter<Arc<AppState>> {
    OpenApiRouter::new()
        .merge(region::routes())
        .merge(comment::routes())
        .merge(dashboard::routes())
        .merge(info::protected_routes())
        .merge(module::routes())
        .merge(module_settings::routes())
        .merge(my_plans::routes())
        .merge(organization::routes())
        .merge(plan::routes())
        .merge(plan_execution::routes())
        .merge(itinerary::routes())
        .merge(navigation::routes())
        .merge(plugin::routes())
        .merge(role::routes())
        .merge(routing::routes())
        .merge(sensor::routes())
        .merge(settings::routes())
        .merge(target_comment::routes())
        .merge(user::protected_routes())
        .merge(vehicle::routes())
}

/// The core's own routes relative to `/api/v1`, for checking module routes
/// against them before anything is mounted.
pub fn core_openapi() -> utoipa::openapi::OpenApi {
    public_router().merge(protected_router()).into_openapi()
}

/// The core's routers get their state before the module routers join them,
/// which arrive with their own state already applied. Each module is nested
/// under its key; its public routes stay outside the guard and the auth layer.
pub fn router(
    state: Arc<AppState>,
    auth_layer: AuthLayer,
    module_routes: Vec<(ModuleKey, ModuleAccess, crate::module::ModuleRoutes)>,
) -> OpenApiRouter {
    let (public, protected) = module_routes.into_iter().fold(
        (
            public_router().with_state(state.clone()),
            protected_router().with_state(state),
        ),
        |(public, protected), (key, access, routes)| {
            let prefix = format!("/{key}");
            (
                public.nest(&prefix, routes.public),
                protected.nest(
                    &prefix,
                    routes.protected.layer(middleware::from_fn_with_state(
                        access,
                        crate::http::module_guard::module_guard,
                    )),
                ),
            )
        },
    );
    public.merge(protected.layer(middleware::from_fn_with_state(
        auth_layer,
        crate::http::auth::auth_middleware,
    )))
}
