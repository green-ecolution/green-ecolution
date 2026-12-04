use std::sync::Arc;

use axum::{extract::State, http::StatusCode};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use domain::{Id, shared::pagination::Pagination};
use module_kit::{
    error::ServiceError,
    http::{
        auth::AuthUserExtractor,
        dto::{ListResponse, TransferRequest},
        error::ErrorBody,
        extractors::{Json, Path, Query},
        responses::{
            CreateResponses, DeleteResponses, ListResponses, ReadResponses, TransferResponses,
            UpdateResponses,
        },
    },
};
use waste_domain::waste_bin::WasteBinUpdate;

use super::{
    dto::{WasteBinCreateRequest, WasteBinListParams, WasteBinResponse, WasteBinUpdateRequest},
    state::WasteHttpState,
};
use crate::service::waste_bin_service::WasteBinListQuery;

pub fn routes() -> OpenApiRouter<Arc<WasteHttpState>> {
    OpenApiRouter::new()
        .routes(routes!(list_waste_bins, create_waste_bin))
        .routes(routes!(get_waste_bin, update_waste_bin, delete_waste_bin))
        .routes(routes!(transfer_waste_bin))
}

#[utoipa::path(get, path = "/waste-bins", tag = "WasteBins",
    operation_id = "listWasteBins",
    summary = "List waste bins",
    description = "Returns a paginated list of the waste bins visible to the caller in organizations where the waste module is active, sorted by number. \
                   `number` filters by a case-insensitive substring. `fill_state` is judged per bin by the full threshold and sensor \
                   offline period of the bin's own organization, the same rules that label it.",
    params(WasteBinListParams),
    responses(
        (status = 200, description = "Paginated list of waste bins", body = ListResponse<WasteBinResponse>),
        ListResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_waste_bins(
    State(state): State<Arc<WasteHttpState>>,
    user: AuthUserExtractor,
    Query(params): Query<WasteBinListParams>,
) -> Result<Json<ListResponse<WasteBinResponse>>, ServiceError> {
    let pagination = Pagination::new(params.page, params.per_page);
    let visible = state.bins_access.list(user.caller()).await?;
    let query = WasteBinListQuery {
        number: params.number,
        organization_id: params.organization_id.map(Id::new),
        fill_state: params.fill_state.map(Into::into),
        fullest_first: false,
    };
    let result = state.bins.list(query, pagination, &visible).await?;
    Ok(Json(
        ListResponse::from_page(result.page, &pagination)
            .with_total_unfiltered(result.total_unfiltered),
    ))
}

#[utoipa::path(get, path = "/waste-bins/{waste_bin_id}", tag = "WasteBins",
    operation_id = "getWasteBin",
    summary = "Get a waste bin by ID",
    params(("waste_bin_id" = Uuid, Path, description = "Waste bin ID")),
    responses(
        (status = 200, description = "Waste bin found", body = WasteBinResponse),
        ReadResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(waste_bin.id = %id))]
pub async fn get_waste_bin(
    State(state): State<Arc<WasteHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
) -> Result<Json<WasteBinResponse>, ServiceError> {
    let bin = state.bins.get(Id::new(id)).await?;
    state
        .bins_access
        .read(user.caller(), bin.view.organization_id)
        .await?;
    Ok(Json(WasteBinResponse::from(&bin)))
}

#[utoipa::path(post, path = "/waste-bins", tag = "WasteBins",
    operation_id = "createWasteBin",
    summary = "Create a waste bin",
    description = "Creates a waste bin in `organization_id`, or in the caller's own organization when none is given.",
    request_body = WasteBinCreateRequest,
    responses(
        (status = 201, description = "Waste bin created", body = WasteBinResponse),
        CreateResponses,
        (status = 400, description = "Invalid input, e.g. a depth outside 1-1000 cm (code `request.validation_failed`)", body = ErrorBody),
        (status = 409, description = "The number is already used in the organization (code `waste_bin.number_taken`)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn create_waste_bin(
    State(state): State<Arc<WasteHttpState>>,
    user: AuthUserExtractor,
    Json(req): Json<WasteBinCreateRequest>,
) -> Result<(StatusCode, Json<WasteBinResponse>), ServiceError> {
    let org = state
        .bins_access
        .create(user.caller(), req.organization_id)
        .await?;
    let bin = state.bins.create(req.into_draft(org)?).await?;
    Ok((StatusCode::CREATED, Json(WasteBinResponse::from(&bin))))
}

#[utoipa::path(put, path = "/waste-bins/{waste_bin_id}", tag = "WasteBins",
    operation_id = "updateWasteBin",
    summary = "Update a waste bin",
    description = "Replaces number, position, volume and depth of a waste bin. Fill level and organization stay unchanged.",
    params(("waste_bin_id" = Uuid, Path, description = "Waste bin ID")),
    request_body = WasteBinUpdateRequest,
    responses(
        (status = 200, description = "Waste bin updated", body = WasteBinResponse),
        UpdateResponses,
        (status = 409, description = "The number is already used in the organization (code `waste_bin.number_taken`)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(waste_bin.id = %id))]
pub async fn update_waste_bin(
    State(state): State<Arc<WasteHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
    Json(req): Json<WasteBinUpdateRequest>,
) -> Result<Json<WasteBinResponse>, ServiceError> {
    let current = state.bins.get(Id::new(id)).await?;
    state
        .bins_access
        .update(user.caller(), current.view.organization_id)
        .await?;
    let bin = state
        .bins
        .update(Id::new(id), WasteBinUpdate::try_from(req)?)
        .await?;
    Ok(Json(WasteBinResponse::from(&bin)))
}

#[utoipa::path(delete, path = "/waste-bins/{waste_bin_id}", tag = "WasteBins",
    operation_id = "deleteWasteBin",
    summary = "Delete a waste bin",
    description = "Deletes a waste bin, releases its sensor, removes it from every collection plan and deletes its comments.",
    params(("waste_bin_id" = Uuid, Path, description = "Waste bin ID")),
    responses(
        (status = 204, description = "Waste bin deleted"),
        DeleteResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(waste_bin.id = %id))]
pub async fn delete_waste_bin(
    State(state): State<Arc<WasteHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    let current = state.bins.get(Id::new(id)).await?;
    state
        .bins_access
        .delete(user.caller(), current.view.organization_id)
        .await?;
    state.bins.delete(Id::new(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(patch, path = "/waste-bins/{waste_bin_id}/organization", tag = "WasteBins",
    operation_id = "transferWasteBin",
    summary = "Transfer a waste bin to another organization",
    description = "Moves a waste bin, and an attached sensor with it, to another organization. \
                   Requires `waste_bin:update` and an active waste module in both the source and the target organization.",
    params(("waste_bin_id" = Uuid, Path, description = "Waste bin ID")),
    request_body = TransferRequest,
    responses(
        (status = 204, description = "Waste bin transferred"),
        TransferResponses,
        (status = 409, description = "The number is already used in the target organization (code `waste_bin.number_taken`)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(waste_bin.id = %id))]
pub async fn transfer_waste_bin(
    State(state): State<Arc<WasteHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
    Json(req): Json<TransferRequest>,
) -> Result<StatusCode, ServiceError> {
    let current = state.bins.get(Id::new(id)).await?;
    state
        .bins_access
        .transfer(
            user.caller(),
            current.view.organization_id,
            Id::new(req.organization_id),
        )
        .await?;
    state
        .bins
        .transfer(Id::new(id), Id::new(req.organization_id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
