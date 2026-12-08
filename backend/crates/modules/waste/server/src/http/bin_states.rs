use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

use axum::extract::State;
use chrono::Utc;
use domain::{Id, RepositoryError, organization::Organization};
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

use super::{dto::BinStateResponse, state::WasteHttpState};
use crate::infra::pg_bin_state::StateScope;

pub fn routes() -> OpenApiRouter<Arc<WasteHttpState>> {
    OpenApiRouter::new().routes(routes!(bin_states_by_ids, bin_states_in_bbox))
}

/// Bins outside the organizations where the caller reads bins with waste on are left out.
async fn answer(
    state: &WasteHttpState,
    user: &AuthUserExtractor,
    scope: StateScope,
) -> Result<Json<HashMap<String, BinStateResponse>>, ServiceError> {
    let orgs = state
        .bins_access
        .list(user.caller())
        .await?
        .into_raw_ids()
        .unwrap_or_default();
    let rows = state.states.states_in(orgs, scope).await?;
    let now = Utc::now();
    let owners: BTreeSet<Id<Organization>> = rows.iter().map(|r| r.organization_id).collect();
    let mut rules = HashMap::new();
    for org in owners {
        rules.insert(org, state.fill_rules.rules_for(org).await?);
    }
    rows.into_iter()
        .map(|row| {
            let rule = rules.get(&row.organization_id).ok_or_else(|| {
                RepositoryError::Internal("no fill rules resolved for a listed bin".into())
            })?;
            let fill_state = row.state.fill_state(rule.threshold, now, rule.stale_after);
            Ok((
                row.state.bin_id.value().to_string(),
                BinStateResponse::new(&row.state, fill_state),
            ))
        })
        .collect::<Result<HashMap<_, _>, ServiceError>>()
        .map(Json)
}

#[utoipa::path(post, path = "/waste/bins/states", tag = "WasteBinStates",
    operation_id = "binStatesByIds",
    summary = "Fill states of the given bins",
    request_body = ObjectIdsBody,
    responses(
        (status = 200, description = "Fill state per bin ID", body = HashMap<String, BinStateResponse>),
        (status = 400, description = "No ids, or more than 1000", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn bin_states_by_ids(
    State(state): State<Arc<WasteHttpState>>,
    user: AuthUserExtractor,
    Json(body): Json<ObjectIdsBody>,
) -> Result<Json<HashMap<String, BinStateResponse>>, ServiceError> {
    answer(&state, &user, StateScope::Ids(body.checked()?)).await
}

#[utoipa::path(get, path = "/waste/bins/states", tag = "WasteBinStates",
    operation_id = "binStatesInBbox",
    summary = "Fill states of the bins in a map section",
    params(BboxQuery),
    responses(
        (status = 200, description = "Fill state per bin ID", body = HashMap<String, BinStateResponse>),
        (status = 400, description = "Malformed bbox", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn bin_states_in_bbox(
    State(state): State<Arc<WasteHttpState>>,
    user: AuthUserExtractor,
    Query(query): Query<BboxQuery>,
) -> Result<Json<HashMap<String, BinStateResponse>>, ServiceError> {
    answer(&state, &user, StateScope::Bbox(query.parse()?)).await
}
