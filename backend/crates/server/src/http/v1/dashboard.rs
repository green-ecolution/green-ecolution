use std::sync::Arc;

use axum::extract::State;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    http::{
        AppState,
        auth::extractor::AuthUserExtractor,
        extractors::Json,
        v1::{dto::dashboard::DashboardResponse, error::ErrorBody},
    },
    service::ServiceError,
};

pub fn routes() -> OpenApiRouter<Arc<AppState>> {
    OpenApiRouter::new().routes(routes!(get_dashboard))
}

#[utoipa::path(get, path = "/dashboard", tag = "Dashboard",
    operation_id = "get_dashboard",
    summary = "Get the start page figures",
    description = "Returns the figures, the ranked attention list and the object totals of the start page. \
                   Every part is limited to what the caller may read inside the current organization scope; \
                   a part the caller may not read, or whose module is off, is absent.",
    responses(
        (status = 200, description = "Start page data", body = DashboardResponse),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Invalid organization scope", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn get_dashboard(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
) -> Result<Json<DashboardResponse>, ServiceError> {
    let dashboard = state.dashboard.get(user.caller()).await?;
    Ok(Json(DashboardResponse::from(&dashboard)))
}
