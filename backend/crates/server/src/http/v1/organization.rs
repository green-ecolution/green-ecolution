use std::sync::Arc;

use crate::http::v1::error::ErrorBody;

use crate::http::extractors::{Json, Path};
use axum::{extract::State, http::StatusCode};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    http::{
        AppState,
        auth::extractor::AuthUserExtractor,
        v1::dto::organization::{
            OrganizationCreateRequest, OrganizationDetailResponse,
            OrganizationResourceCountsResponse, OrganizationResponse, OrganizationUpdateRequest,
        },
        v1::scope::resolve_target_org,
    },
    service::ServiceError,
};
use domain::{
    Id,
    authorization::{Action, Permission, ResourceKey},
    organization::{OrganizationDraft, OrganizationName},
    shared::address::Address,
};

pub fn routes() -> OpenApiRouter<Arc<AppState>> {
    OpenApiRouter::new()
        .routes(routes!(list_organizations, create_organization))
        .routes(routes!(list_organization_resource_counts))
        .routes(routes!(
            get_organization,
            update_organization,
            delete_organization
        ))
}

#[utoipa::path(get, path = "/organizations", tag = "Organizations",
    operation_id = "listOrganizations",
    summary = "List visible organizations",
    description = "Returns the caller's organization subtree as a flat list; clients rebuild the tree via parent_id. Requires organization:read.",
    responses(
        (status = 200, description = "The organizations visible to the caller", body = Vec<OrganizationResponse>),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 422, description = "Acting user has no organization and none was given", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_organizations(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
) -> Result<Json<Vec<OrganizationResponse>>, ServiceError> {
    let read = Permission::new(ResourceKey::ORGANIZATION, Action::Read);
    let scope = resolve_target_org(
        &*state.user_service,
        &*state.authorization_service,
        user.caller(),
        None,
    )
    .await?;
    state
        .authorization_service
        .require(user.caller(), read, scope)
        .await?;
    // The gate only proves the caller may read *somewhere*; a tenant must not
    // see the addresses and contact people of sibling tenants.
    let visible = state
        .authorization_service
        .visible_orgs_for(user.caller(), read)
        .await?;
    let views = state.organization_service.list().await?;
    Ok(Json(
        views
            .iter()
            .filter(|view| visible.allows(view.id))
            .map(Into::into)
            .collect(),
    ))
}

#[utoipa::path(get, path = "/organizations/resource-counts", tag = "Organizations",
    operation_id = "listOrganizationResourceCounts",
    summary = "Resource counts per visible organization",
    description = "Sensors, non-archived vehicles and operation plans per organization, each counted over the organization's whole subtree. One entry per organization visible to the caller. Requires organization:read.",
    responses(
        (status = 200, description = "Counts per visible organization", body = Vec<OrganizationResourceCountsResponse>),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 422, description = "Acting user has no organization and none was given", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_organization_resource_counts(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
) -> Result<Json<Vec<OrganizationResourceCountsResponse>>, ServiceError> {
    let read = Permission::new(ResourceKey::ORGANIZATION, Action::Read);
    let scope = resolve_target_org(
        &*state.user_service,
        &*state.authorization_service,
        user.caller(),
        None,
    )
    .await?;
    state
        .authorization_service
        .require(user.caller(), read, scope)
        .await?;
    let visible = state
        .authorization_service
        .visible_orgs_for(user.caller(), read)
        .await?;
    let counts = state.organization_service.resource_counts().await?;
    let mut items: Vec<OrganizationResourceCountsResponse> = counts
        .into_iter()
        .filter(|(id, _)| visible.allows(*id))
        .map(|(id, c)| OrganizationResourceCountsResponse {
            organization_id: id.to_string(),
            sensor_count: c.sensor_count,
            vehicle_count: c.vehicle_count,
            plan_count: c.plan_count,
        })
        .collect();
    // HashMap order is arbitrary; a stable body keeps clients and tests simple.
    items.sort_by(|a, b| a.organization_id.cmp(&b.organization_id));
    Ok(Json(items))
}

#[utoipa::path(get, path = "/organizations/{org_id}", tag = "Organizations",
    operation_id = "getOrganization",
    summary = "Get a single organization",
    description = "Includes the resolved contact person. Requires organization:read.",
    params(("org_id" = Uuid, Path, description = "Organization id")),
    responses(
        (status = 200, description = "The organization", body = OrganizationDetailResponse),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 404, description = "Not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn get_organization(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(org_id): Path<Uuid>,
) -> Result<Json<OrganizationDetailResponse>, ServiceError> {
    let id = Id::new(org_id);
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::ORGANIZATION, Action::Read),
            id,
        )
        .await?;
    let view = state.organization_service.detail(id).await?;
    Ok(Json((&view).into()))
}

#[utoipa::path(post, path = "/organizations", tag = "Organizations",
    operation_id = "createOrganization",
    summary = "Create an organization",
    description = "Creates a sub-organization under parent_id and instantiates copies of all role templates. Requires organization:create in the parent organization.",
    request_body = OrganizationCreateRequest,
    responses(
        (status = 201, description = "Created", body = OrganizationResponse),
        (status = 400, description = "Invalid input", body = ErrorBody),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 409, description = "Sibling name conflict (code `resource.already_exists`)", body = ErrorBody),
        (status = 422, description = "Parent does not exist", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn create_organization(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Json(req): Json<OrganizationCreateRequest>,
) -> Result<(StatusCode, Json<OrganizationResponse>), ServiceError> {
    let parent = Id::new(req.parent_id);
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::ORGANIZATION, Action::Create),
            parent,
        )
        .await?;
    let draft = OrganizationDraft {
        name: OrganizationName::new(req.name)?,
        parent_id: parent,
    };
    let view = state.organization_service.create(draft).await?;
    Ok((StatusCode::CREATED, Json((&view).into())))
}

#[utoipa::path(put, path = "/organizations/{org_id}", tag = "Organizations",
    operation_id = "updateOrganization",
    summary = "Update an organization",
    description = "Replaces name, address and contact person. An omitted field clears the stored value. The contact person must be a member of this organization.",
    params(("org_id" = Uuid, Path, description = "Organization id")),
    request_body = OrganizationUpdateRequest,
    responses(
        (status = 200, description = "Updated", body = OrganizationResponse),
        (status = 400, description = "Invalid input", body = ErrorBody),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 404, description = "Not found", body = ErrorBody),
        (status = 409, description = "Name conflict or root organization (codes `resource.already_exists`, `conflict.root_organization_immutable`)", body = ErrorBody),
        (status = 422, description = "Contact person is not a member of this organization", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn update_organization(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(org_id): Path<Uuid>,
    Json(req): Json<OrganizationUpdateRequest>,
) -> Result<Json<OrganizationResponse>, ServiceError> {
    let id = Id::new(org_id);
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::ORGANIZATION, Action::Update),
            id,
        )
        .await?;
    let address = req.address.map(Address::try_from).transpose()?;
    let view = state
        .organization_service
        .update(
            id,
            OrganizationName::new(req.name)?,
            address,
            req.contact_person_id,
        )
        .await?;
    Ok(Json((&view).into()))
}

#[utoipa::path(delete, path = "/organizations/{org_id}", tag = "Organizations",
    operation_id = "deleteOrganization",
    summary = "Delete an empty organization",
    params(("org_id" = Uuid, Path, description = "Organization id")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 404, description = "Not found", body = ErrorBody),
        (status = 409, description = "Organization still has children or users, or is the root (codes `conflict.organization_not_empty`, `conflict.root_organization_immutable`)", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn delete_organization(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(org_id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    let id = Id::new(org_id);
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::ORGANIZATION, Action::Delete),
            id,
        )
        .await?;
    state.organization_service.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
