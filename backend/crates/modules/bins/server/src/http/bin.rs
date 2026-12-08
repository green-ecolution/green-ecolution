use std::sync::Arc;

use axum::{extract::State, http::StatusCode};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use bins_domain::bin::{BinSearchQuery, BinUpdate};
use domain::{
    Id,
    authorization::{Action, Permission},
    shared::pagination::Pagination,
};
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
    list::contributed::ContributedFilterParams,
};

use super::{
    dto::{BinCreateRequest, BinListParams, BinResponse, BinUpdateRequest},
    state::BinsHttpState,
};
use crate::resources::WASTE_BIN;

pub fn routes() -> OpenApiRouter<Arc<BinsHttpState>> {
    OpenApiRouter::new()
        .routes(routes!(list_bins, create_bin))
        .routes(routes!(get_bin, update_bin, delete_bin))
        .routes(routes!(transfer_bin))
}

#[utoipa::path(get, path = "/bins", tag = "Bins",
    operation_id = "listBins",
    summary = "List bins",
    description = "Returns a paginated list of the bins visible to the caller in organizations where the bins module is active, sorted by number. \
                   `number` filters by a case-insensitive substring. Task modules built on bins add filters as `<module>.<name>` parameters.",
    params(BinListParams),
    responses(
        (status = 200, description = "Paginated list of bins", body = ListResponse<BinResponse>),
        ListResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_bins(
    State(state): State<Arc<BinsHttpState>>,
    user: AuthUserExtractor,
    Query(params): Query<BinListParams>,
    contributed: ContributedFilterParams,
) -> Result<Json<ListResponse<BinResponse>>, ServiceError> {
    let pagination = Pagination::new(params.page, params.per_page);
    let visible = state
        .bins_access
        .list(user.caller())
        .await?
        .into_raw_ids()
        .unwrap_or_default();
    let filters = state
        .filters
        .resolve(
            user.caller(),
            Permission::new(WASTE_BIN, Action::Read),
            &contributed,
        )
        .await?;
    let query = BinSearchQuery {
        number: params.number,
        organization_id: params.organization_id.map(Id::new),
    };
    let result = state.bins.list(query, visible, filters, pagination).await?;
    Ok(Json(
        ListResponse::from_page(result.page, &pagination)
            .with_total_unfiltered(result.total_unfiltered),
    ))
}

#[utoipa::path(get, path = "/bins/{bin_id}", tag = "Bins",
    operation_id = "getBin",
    summary = "Get a bin by ID",
    params(("bin_id" = Uuid, Path, description = "Bin ID")),
    responses(
        (status = 200, description = "Bin found", body = BinResponse),
        ReadResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(bin.id = %id))]
pub async fn get_bin(
    State(state): State<Arc<BinsHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
) -> Result<Json<BinResponse>, ServiceError> {
    let bin = state.bins.get(Id::new(id)).await?;
    state
        .bins_access
        .read(user.caller(), bin.organization_id)
        .await?;
    Ok(Json(BinResponse::from(&bin)))
}

#[utoipa::path(post, path = "/bins", tag = "Bins",
    operation_id = "createBin",
    summary = "Create a bin",
    description = "Creates a bin in `organization_id`, or in the caller's own organization when none is given.",
    request_body = BinCreateRequest,
    responses(
        (status = 201, description = "Bin created", body = BinResponse),
        CreateResponses,
        (status = 400, description = "Invalid input, e.g. a depth outside 1-1000 cm (code `request.validation_failed`)", body = ErrorBody),
        (status = 409, description = "The number is already used in the organization (code `bins.bin.number_taken`)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn create_bin(
    State(state): State<Arc<BinsHttpState>>,
    user: AuthUserExtractor,
    Json(req): Json<BinCreateRequest>,
) -> Result<(StatusCode, Json<BinResponse>), ServiceError> {
    let org = state
        .bins_access
        .create(user.caller(), req.organization_id)
        .await?;
    let bin = state.bins.create(req.into_draft(org)?).await?;
    Ok((StatusCode::CREATED, Json(BinResponse::from(&bin))))
}

#[utoipa::path(put, path = "/bins/{bin_id}", tag = "Bins",
    operation_id = "updateBin",
    summary = "Update a bin",
    description = "Replaces number, position, volume and depth of a bin. The organization stays unchanged.",
    params(("bin_id" = Uuid, Path, description = "Bin ID")),
    request_body = BinUpdateRequest,
    responses(
        (status = 200, description = "Bin updated", body = BinResponse),
        UpdateResponses,
        (status = 409, description = "The number is already used in the organization (code `bins.bin.number_taken`)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(bin.id = %id))]
pub async fn update_bin(
    State(state): State<Arc<BinsHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
    Json(req): Json<BinUpdateRequest>,
) -> Result<Json<BinResponse>, ServiceError> {
    let current = state.bins.get(Id::new(id)).await?;
    state
        .bins_access
        .update(user.caller(), current.organization_id)
        .await?;
    let bin = state
        .bins
        .update(Id::new(id), BinUpdate::try_from(req)?)
        .await?;
    Ok(Json(BinResponse::from(&bin)))
}

#[utoipa::path(delete, path = "/bins/{bin_id}", tag = "Bins",
    operation_id = "deleteBin",
    summary = "Delete a bin",
    description = "Deletes a bin, releases its sensor and deletes its comments. Task modules built on bins drop what they keep about it, e.g. its stops in tours.",
    params(("bin_id" = Uuid, Path, description = "Bin ID")),
    responses(
        (status = 204, description = "Bin deleted"),
        DeleteResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(bin.id = %id))]
pub async fn delete_bin(
    State(state): State<Arc<BinsHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    let current = state.bins.get(Id::new(id)).await?;
    state
        .bins_access
        .delete(user.caller(), current.organization_id)
        .await?;
    state.bins.delete(Id::new(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(patch, path = "/bins/{bin_id}/organization", tag = "Bins",
    operation_id = "transferBin",
    summary = "Transfer a bin to another organization",
    description = "Moves a bin, and an attached sensor with it, to another organization. \
                   Requires `waste_bin:update` and an active bins module in both the source and the target organization.",
    params(("bin_id" = Uuid, Path, description = "Bin ID")),
    request_body = TransferRequest,
    responses(
        (status = 204, description = "Bin transferred"),
        TransferResponses,
        (status = 409, description = "The number is already used in the target organization (code `bins.bin.number_taken`)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(bin.id = %id))]
pub async fn transfer_bin(
    State(state): State<Arc<BinsHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
    Json(req): Json<TransferRequest>,
) -> Result<StatusCode, ServiceError> {
    let current = state.bins.get(Id::new(id)).await?;
    state
        .bins_access
        .transfer(
            user.caller(),
            current.organization_id,
            Id::new(req.organization_id),
        )
        .await?;
    state
        .bins
        .transfer(Id::new(id), Id::new(req.organization_id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
