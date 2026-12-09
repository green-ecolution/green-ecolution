use std::{collections::HashMap, sync::Arc};

use axum::extract::State;
use module_kit::{
    error::ServiceError,
    http::{
        auth::AuthUserExtractor,
        error::ErrorBody,
        extractors::{Json, Query},
        objects::{BboxQuery, ObjectIdsBody},
    },
};
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{dto::tree_state::TreeStateResponse, state::IrrigationHttpState};
use crate::infra::pg_tree_state::StateScope;

pub fn routes() -> OpenApiRouter<Arc<IrrigationHttpState>> {
    OpenApiRouter::new().routes(routes!(tree_states_by_ids, tree_states_in_bbox))
}

/// Trees outside the organizations where the caller reads trees with irrigation on are left out.
async fn answer(
    state: &IrrigationHttpState,
    user: &AuthUserExtractor,
    scope: StateScope,
) -> Result<Json<HashMap<String, TreeStateResponse>>, ServiceError> {
    let orgs = state
        .trees_access
        .list(user.caller())
        .await?
        .into_raw_ids()
        .unwrap_or_default();
    let views = state.tree_states.states_in(orgs, scope).await?;
    Ok(Json(
        views
            .into_iter()
            .map(|view| (view.tree_id.to_string(), view.into()))
            .collect(),
    ))
}

#[utoipa::path(post, path = "/irrigation/trees/states", tag = "IrrigationTreeStates",
    operation_id = "treeStatesByIds",
    summary = "Watering states of the given trees",
    request_body = ObjectIdsBody,
    responses(
        (status = 200, description = "Watering state per tree ID", body = HashMap<String, TreeStateResponse>),
        (status = 400, description = "No ids, or more than 1000", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn tree_states_by_ids(
    State(state): State<Arc<IrrigationHttpState>>,
    user: AuthUserExtractor,
    Json(body): Json<ObjectIdsBody>,
) -> Result<Json<HashMap<String, TreeStateResponse>>, ServiceError> {
    answer(&state, &user, StateScope::Ids(body.checked()?)).await
}

#[utoipa::path(get, path = "/irrigation/trees/states", tag = "IrrigationTreeStates",
    operation_id = "treeStatesInBbox",
    summary = "Watering states of the trees in a map section",
    params(BboxQuery),
    responses(
        (status = 200, description = "Watering state per tree ID", body = HashMap<String, TreeStateResponse>),
        (status = 400, description = "Malformed bbox", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn tree_states_in_bbox(
    State(state): State<Arc<IrrigationHttpState>>,
    user: AuthUserExtractor,
    Query(query): Query<BboxQuery>,
) -> Result<Json<HashMap<String, TreeStateResponse>>, ServiceError> {
    answer(&state, &user, StateScope::Bbox(query.parse()?)).await
}
