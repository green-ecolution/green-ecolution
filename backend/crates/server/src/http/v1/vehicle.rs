use std::sync::Arc;

use crate::http::v1::error::ErrorBody;

use crate::http::extractors::{Json, Path, Query};
use axum::{extract::State, http::StatusCode};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    http::{
        AppState,
        auth::extractor::AuthUserExtractor,
        v1::{
            dto::{
                ListResponse, TransferRequest,
                vehicle::{
                    VehicleCreateRequest, VehicleListParams, VehicleResponse, VehicleUpdateRequest,
                },
            },
            pagination::PaginationParams,
            scope,
        },
    },
    service::ServiceError,
};
use domain::{
    Id,
    authorization::{Action, Permission, ResourceKey},
    shared::{pagination::Pagination, sort::SortDirection},
    vehicle::{ArchiveFilterKind, VehicleSearchQuery, VehicleSort},
};

pub fn routes() -> OpenApiRouter<Arc<AppState>> {
    OpenApiRouter::new()
        .routes(routes!(list_vehicles, create_vehicle))
        .routes(routes!(list_archived_vehicles))
        .routes(routes!(archive_vehicle))
        .routes(routes!(get_vehicle_by_plate))
        .routes(routes!(get_vehicle, update_vehicle, delete_vehicle))
        .routes(routes!(transfer_vehicle))
}

const VEHICLE_LIST_Q_MAX_LEN: usize = 100;

#[utoipa::path(get, path = "/vehicles", tag = "Vehicles",
    operation_id = "listVehicles",
    summary = "List all vehicles",
    description = "Returns a paginated list of active vehicles. \
                   Optional `q` parameter case-insensitively filters by number plate, model or description. \
                   Optional filter parameters (status, type, driving_license, archive) narrow the result; array parameters are repeatable. \
                   Optional `sort` (number_plate, capacity, model, type) and `order` (asc, desc) control the result order; the default is number_plate ascending. \
                   `sort=capacity` needs `capacity_kind` and orders by that kind's amount, 0 where a vehicle has none.",
    params(VehicleListParams),
    responses(
        (status = 200, description = "Paginated list of vehicles", body = ListResponse<VehicleResponse>),
        (status = 400, description = "Invalid query parameter", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(query.len = tracing::field::Empty))]
pub async fn list_vehicles(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Query(params): Query<VehicleListParams>,
) -> Result<Json<ListResponse<VehicleResponse>>, ServiceError> {
    let pagination = Pagination::new(params.page, params.per_page);

    let q = params
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    if let Some(ref qv) = q
        && qv.chars().count() > VEHICLE_LIST_Q_MAX_LEN
    {
        return Err(ServiceError::InvalidInput(format!(
            "q must be at most {VEHICLE_LIST_Q_MAX_LEN} characters"
        )));
    }

    if let Some(ref qv) = q {
        tracing::Span::current().record("query.len", qv.chars().count());
    }

    let visible = state
        .authorization_service
        .visible_orgs_for(
            user.caller(),
            Permission::new(ResourceKey::VEHICLE, Action::Read),
        )
        .await?;

    let sort = VehicleSort {
        field: params
            .sort
            .map(|sort| sort.into_field(params.capacity_kind.as_deref()))
            .transpose()?
            .unwrap_or_default(),
        direction: params.order.map(SortDirection::from).unwrap_or_default(),
    };

    let query = VehicleSearchQuery {
        q,
        statuses: params
            .status
            .into_iter()
            .map(domain::vehicle::VehicleStatus::from)
            .collect(),
        types: params
            .vehicle_type
            .into_iter()
            .map(domain::vehicle::VehicleType::from)
            .collect(),
        driving_licenses: params
            .driving_license
            .into_iter()
            .map(domain::vehicle::DrivingLicense::from)
            .collect(),
        archive: params
            .archive
            .map(ArchiveFilterKind::from)
            .unwrap_or_default(),
        sort,
        visible,
        ..VehicleSearchQuery::default()
    };
    let result = state.vehicle_service.search_view(query, pagination).await?;
    let response = ListResponse::<VehicleResponse>::from_page(result.page, &pagination)
        .with_total_unfiltered(result.total_unfiltered);
    Ok(Json(response))
}

#[utoipa::path(get, path = "/vehicles/{vehicle_id}", tag = "Vehicles",
    operation_id = "getVehicle",
    summary = "Get a vehicle",
    description = "Returns a single vehicle by its ID.",
    params(("vehicle_id" = uuid::Uuid, Path, description = "Vehicle ID")),
    responses(
        (status = 200, description = "Vehicle found", body = VehicleResponse),
        (status = 404, description = "Vehicle not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(vehicle.id = %id))]
pub async fn get_vehicle(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
) -> Result<Json<VehicleResponse>, ServiceError> {
    let view = state.vehicle_service.view_by_id(Id::new(id)).await?;
    let ctx = state
        .authorization_service
        .context_for(user.caller())
        .await?;
    scope::ensure_visible(
        &ctx,
        Permission::new(ResourceKey::VEHICLE, Action::Read),
        view.organization_id,
    )?;
    Ok(Json(VehicleResponse::from(&view)))
}

#[utoipa::path(post, path = "/vehicles", tag = "Vehicles",
    operation_id = "createVehicle",
    summary = "Create a vehicle",
    description = "Registers a new vehicle.",
    request_body = VehicleCreateRequest,
    responses(
        (status = 201, description = "Vehicle created", body = VehicleResponse),
        (status = 400, description = "Invalid input", body = ErrorBody),
        (status = 409, description = "Number plate already exists (code `resource.already_exists`)", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn create_vehicle(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Json(entity): Json<VehicleCreateRequest>,
) -> Result<(StatusCode, Json<VehicleResponse>), ServiceError> {
    let org = scope::resolve_target_org(
        &*state.user_service,
        &*state.authorization_service,
        user.caller(),
        entity.organization_id,
    )
    .await?;
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::VEHICLE, Action::Create),
            org,
        )
        .await?;
    let draft = entity.into_draft(org)?;
    let vehicle = state.vehicle_service.create(draft).await?;
    let view = state.vehicle_service.view_by_id(vehicle.id).await?;
    Ok((StatusCode::CREATED, Json(VehicleResponse::from(&view))))
}

#[utoipa::path(put, path = "/vehicles/{vehicle_id}", tag = "Vehicles",
    operation_id = "updateVehicle",
    summary = "Update a vehicle",
    description = "Updates the details of an existing vehicle.",
    params(("vehicle_id" = uuid::Uuid, Path, description = "Vehicle ID")),
    request_body = VehicleUpdateRequest,
    responses(
        (status = 200, description = "Vehicle updated", body = VehicleResponse),
        (status = 403, description = "Missing vehicle:update in the owning organization", body = ErrorBody),
        (status = 404, description = "Vehicle not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(vehicle.id = %id))]
pub async fn update_vehicle(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
    Json(entity): Json<VehicleUpdateRequest>,
) -> Result<Json<VehicleResponse>, ServiceError> {
    let current = state.vehicle_service.view_by_id(Id::new(id)).await?;
    let ctx = state
        .authorization_service
        .context_for(user.caller())
        .await?;
    scope::ensure_visible(
        &ctx,
        Permission::new(ResourceKey::VEHICLE, Action::Read),
        current.organization_id,
    )?;
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::VEHICLE, Action::Update),
            Id::new(current.organization_id),
        )
        .await?;
    let update = entity.into_update()?;
    let vehicle = state.vehicle_service.replace(Id::new(id), update).await?;
    let view = state.vehicle_service.view_by_id(vehicle.id).await?;
    Ok(Json(VehicleResponse::from(&view)))
}

#[utoipa::path(delete, path = "/vehicles/{vehicle_id}", tag = "Vehicles",
    operation_id = "deleteVehicle",
    summary = "Delete a vehicle",
    description = "Permanently deletes a vehicle.",
    params(("vehicle_id" = uuid::Uuid, Path, description = "Vehicle ID")),
    responses(
        (status = 204, description = "Vehicle deleted"),
        (status = 403, description = "Missing vehicle:delete in the owning organization", body = ErrorBody),
        (status = 404, description = "Vehicle not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(vehicle.id = %id))]
pub async fn delete_vehicle(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
) -> Result<StatusCode, ServiceError> {
    let current = state.vehicle_service.view_by_id(Id::new(id)).await?;
    let ctx = state
        .authorization_service
        .context_for(user.caller())
        .await?;
    scope::ensure_visible(
        &ctx,
        Permission::new(ResourceKey::VEHICLE, Action::Read),
        current.organization_id,
    )?;
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::VEHICLE, Action::Delete),
            Id::new(current.organization_id),
        )
        .await?;
    state.vehicle_service.delete(Id::new(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/vehicles/archived", tag = "Vehicles",
    operation_id = "listArchivedVehicles",
    summary = "List archived vehicles",
    description = "Returns a paginated list of decommissioned vehicles.",
    params(PaginationParams),
    responses(
        (status = 200, description = "Paginated list of archived vehicles", body = ListResponse<VehicleResponse>),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_archived_vehicles(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Query(params): Query<PaginationParams>,
) -> Result<Json<ListResponse<VehicleResponse>>, ServiceError> {
    let pagination = Pagination::from(&params);
    let visible = state
        .authorization_service
        .visible_orgs_for(
            user.caller(),
            Permission::new(ResourceKey::VEHICLE, Action::Read),
        )
        .await?;
    let query = VehicleSearchQuery {
        archive: ArchiveFilterKind::ArchivedOnly,
        visible,
        ..Default::default()
    };
    let result = state.vehicle_service.search_view(query, pagination).await?;
    let response = ListResponse::<VehicleResponse>::from_page(result.page, &pagination);
    Ok(Json(response))
}

#[utoipa::path(post, path = "/vehicles/archived/{vehicle_id}", tag = "Vehicles",
    operation_id = "archiveVehicle",
    summary = "Archive a vehicle",
    description = "Moves a vehicle to the archived state.",
    params(("vehicle_id" = uuid::Uuid, Path, description = "Vehicle ID")),
    responses(
        (status = 204, description = "Vehicle archived"),
        (status = 403, description = "Missing vehicle:update in the owning organization", body = ErrorBody),
        (status = 404, description = "Vehicle not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(vehicle.id = %id))]
pub async fn archive_vehicle(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
) -> Result<StatusCode, ServiceError> {
    let current = state.vehicle_service.view_by_id(Id::new(id)).await?;
    let ctx = state
        .authorization_service
        .context_for(user.caller())
        .await?;
    scope::ensure_visible(
        &ctx,
        Permission::new(ResourceKey::VEHICLE, Action::Read),
        current.organization_id,
    )?;
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::VEHICLE, Action::Update),
            Id::new(current.organization_id),
        )
        .await?;
    state.vehicle_service.archive(Id::new(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/vehicles/plate/{plate}", tag = "Vehicles",
    operation_id = "getVehicleByPlate",
    summary = "Get vehicle by plate",
    description = "Looks up a vehicle by its license plate number.",
    params(("plate" = String, Path, description = "Vehicle number plate")),
    responses(
        (status = 200, description = "Vehicle found", body = VehicleResponse),
        (status = 404, description = "Vehicle not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(vehicle.plate = %plate))]
pub async fn get_vehicle_by_plate(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(plate): Path<String>,
) -> Result<Json<VehicleResponse>, ServiceError> {
    let number_plate = domain::vehicle::NumberPlate::new(plate)?;
    let vehicle = state
        .vehicle_service
        .by_plate(&number_plate)
        .await?
        .ok_or(ServiceError::Repository(domain::RepositoryError::NotFound))?;
    let view = state.vehicle_service.view_by_id(vehicle.id).await?;
    let ctx = state
        .authorization_service
        .context_for(user.caller())
        .await?;
    scope::ensure_visible(
        &ctx,
        Permission::new(ResourceKey::VEHICLE, Action::Read),
        view.organization_id,
    )?;
    Ok(Json(VehicleResponse::from(&view)))
}

#[utoipa::path(patch, path = "/vehicles/{vehicle_id}/organization", tag = "Vehicles",
    operation_id = "transferVehicle", summary = "Transfer a vehicle's ownership to another organization",
    description = "Moves a vehicle to a different owning organization. Requires `vehicle:update` \
                   in both the source and target organization.",
    params(("vehicle_id" = uuid::Uuid, Path, description = "Vehicle ID")),
    request_body = TransferRequest,
    responses(
        (status = 204, description = "Vehicle transferred"),
        (status = 403, description = "Missing vehicle:update in source or target organization", body = ErrorBody),
        (status = 404, description = "Vehicle or organization not found", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(vehicle.id = %id))]
pub async fn transfer_vehicle(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
    Json(req): Json<TransferRequest>,
) -> Result<StatusCode, ServiceError> {
    let current = state.vehicle_service.view_by_id(Id::new(id)).await?;
    let ctx = state
        .authorization_service
        .context_for(user.caller())
        .await?;
    scope::ensure_visible(
        &ctx,
        Permission::new(ResourceKey::VEHICLE, Action::Read),
        current.organization_id,
    )?;
    let perm = Permission::new(ResourceKey::VEHICLE, Action::Update);
    state
        .authorization_service
        .require(user.caller(), perm, Id::new(current.organization_id))
        .await?;
    state
        .authorization_service
        .require(user.caller(), perm, Id::new(req.organization_id))
        .await?;
    state
        .vehicle_service
        .transfer(Id::new(id), Id::new(req.organization_id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
