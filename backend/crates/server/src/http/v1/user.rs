use std::{collections::BTreeSet, sync::Arc};

use crate::http::v1::error::ErrorBody;

use crate::http::extractors::{Json, Path, Query};
use axum::{
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
};
use secrecy::ExposeSecret;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    http::{
        AppState,
        auth::extractor::AuthUserExtractor,
        v1::dto::{
            ListResponse,
            info::MapInfoResponse,
            role::RoleResponse,
            user::{
                AssignRoleRequest, ReachableOrganizationResponse, SetOrganizationRequest,
                UserListParams, UserRegisterRequest, UserRegisterResponse, UserResponse,
                UserUpdateRequest,
            },
        },
        v1::scope::resolve_target_org,
    },
    service::{AuthError, OrganizationMismatch, ServiceError, user_service::UserListFilter},
};
use domain::{
    Id,
    authorization::{Action, Caller, Permission, ResourceKey},
    shared::pagination::Pagination,
    user::UserCreate as DomainUserCreate,
};

pub fn protected_routes() -> OpenApiRouter<Arc<AppState>> {
    OpenApiRouter::new()
        .routes(routes!(list_users, create_user))
        .routes(routes!(get_me))
        .routes(routes!(get_my_map_view))
        .routes(routes!(list_my_organizations))
        .routes(routes!(update_user))
        .routes(routes!(list_user_roles, assign_user_role))
        .routes(routes!(revoke_user_role))
        .routes(routes!(set_user_organization))
}

/// Self-lockout guard: an account may not change its own access path,
/// only its own profile. Callers enforce this; the service methods
/// carry no actor identity.
fn ensure_not_self(actor: Uuid, target: Uuid) -> Result<(), ServiceError> {
    if actor == target {
        return Err(ServiceError::CannotChangeOwnAccess);
    }
    Ok(())
}

#[utoipa::path(get, path = "/users/me", tag = "Users",
    operation_id = "getMe",
    summary = "Get the authenticated user",
    description = "Returns the profile of the currently authenticated user.",
    responses(
        (status = 200, description = "The authenticated user", body = UserResponse),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 404, description = "User not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn get_me(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
) -> Result<Json<UserResponse>, ServiceError> {
    let view = state
        .user_service
        .by_ids(&[user.id])
        .await?
        .into_iter()
        .next()
        .ok_or(ServiceError::Repository(domain::RepositoryError::NotFound))?;
    Ok(Json((&view).into()))
}

#[utoipa::path(get, path = "/users/me/map-view", tag = "Users",
    operation_id = "getMyMapView",
    summary = "Get the map viewport for the authenticated user",
    description = "Returns the centre and bounding box the map opens at for the caller's organization, or for the organization selected via `X-Organization-Scope`, resolved along the organization tree. Falls back to the instance default where the account belongs to no organization. Unlike `/info/map`, which stays unauthenticated and always reports the instance default, this answer is organization-specific and therefore requires a token.",
    responses(
        (status = 200, description = "The map viewport in force for the caller", body = MapInfoResponse),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "The selected organization scope is out of the caller's reach (code `organization_scope.invalid`)", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn get_my_map_view(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
) -> Result<Json<MapInfoResponse>, ServiceError> {
    let view = match user.organization_scope {
        Some(scope) => {
            state
                .authorization_service
                .context_for(user.caller())
                .await?;
            state
                .settings_service
                .map_view_for_organization(scope)
                .await?
        }
        None => state.settings_service.map_view_for_user(user.id).await?,
    };
    Ok(Json(MapInfoResponse::from(view)))
}

#[utoipa::path(get, path = "/users/me/organizations", tag = "Users",
    operation_id = "listMyOrganizations",
    summary = "List the organizations the authenticated user works in",
    description = "Every organization any of the caller's roles reaches, with its parent, for the organization scope switcher. Needs no permission beyond authentication and ignores `X-Organization-Scope`, so the list stays complete while a scope is selected.",
    responses(
        (status = 200, description = "Reachable organizations", body = Vec<ReachableOrganizationResponse>),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_my_organizations(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
) -> Result<Json<Vec<ReachableOrganizationResponse>>, ServiceError> {
    let reachable = state
        .authorization_service
        .context_for(Caller::unscoped(user.id))
        .await?
        .reachable_orgs();
    let organizations = state
        .organization_service
        .list()
        .await?
        .into_iter()
        .filter(|org| reachable.allows(org.id))
        .map(|org| ReachableOrganizationResponse {
            id: org.id.value(),
            name: org.name.as_str().to_owned(),
            parent_id: org.parent_id.map(|id| id.value()),
        })
        .collect();
    Ok(Json(organizations))
}

#[utoipa::path(get, path = "/users", tag = "Users",
    operation_id = "listUsers",
    summary = "List visible users",
    description = "Returns a paginated list of users from the caller's organization subtree, optionally filtered by organization or role. Requires user:read.",
    params(
        ("page" = Option<u64>, Query, description = "Page number to retrieve (1-based)", minimum = 1),
        ("per_page" = Option<u64>, Query, description = "Number of items per page", minimum = 1, maximum = 100),
        ("organization_id" = Option<Uuid>, Query, description = "Filter by organization membership"),
        ("include_descendants" = Option<bool>, Query, description = "With organization_id: include the members of its sub-organizations"),
        ("role_id" = Option<Uuid>, Query, description = "Filter by assigned role"),
        ("query" = Option<String>, Query, description = "Free-text filter over username, first name, last name and email"),
    ),
    responses(
        (status = 200, description = "Paginated list of users", body = ListResponse<UserResponse>),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 422, description = "Acting user has no organization", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_users(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Query(params): Query<UserListParams>,
) -> Result<Json<ListResponse<UserResponse>>, ServiceError> {
    let read = Permission::new(ResourceKey::USER, Action::Read);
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
    // see the members of sibling tenants or of the organization above it.
    let visibility = state
        .authorization_service
        .visible_orgs_for(user.caller(), read)
        .await?;
    let pagination = Pagination::new(params.page, params.per_page);
    let filter = UserListFilter {
        organization_id: params.organization_id.map(Id::new),
        include_descendants: params.include_descendants,
        role_id: params.role_id.map(Id::new),
        // A cleared search field arrives as an empty string; treating it as a
        // filter would match nothing at all.
        query: params
            .query
            .map(|q| q.trim().to_string())
            .filter(|q| !q.is_empty()),
        visibility,
    };
    let page = state.user_service.list(pagination, filter).await?;
    Ok(Json(ListResponse::from_page(page, &pagination)))
}

#[utoipa::path(post, path = "/users", tag = "Users",
    operation_id = "createUser",
    summary = "Register a new user",
    description = "Registers a user in the given organization, assigns the requested roles and answers with the password the account starts with. The password is temporary: the person has to change it at the first login. It is shown in this response only. Requires user:create in the organization, plus each role's permissions must not exceed the caller's own grants.",
    request_body = UserRegisterRequest,
    responses(
        (status = 201, description = "User created", body = UserRegisterResponse),
        (status = 400, description = "Invalid input", body = ErrorBody),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 404, description = "Organization or role not found", body = ErrorBody),
        (status = 409, description = "Role is a template and cannot be assigned (code `conflict.role_template_not_assignable`), or the username or e-mail address is taken (code `user.identity_taken`)", body = ErrorBody),
        (status = 422, description = "Role belongs to another organization (code `organization_mismatch.role_vs_user`)", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn create_user(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Json(req): Json<UserRegisterRequest>,
) -> Result<impl IntoResponse, ServiceError> {
    let entity: DomainUserCreate = req.try_into()?;
    let organization_id = entity.organization_id;
    state
        .authorization_service
        .require(
            user.caller(),
            Permission::new(ResourceKey::USER, Action::Create),
            entity.organization_id,
        )
        .await?;
    for role_id in &entity.role_ids {
        let role = state.role_service.by_id(*role_id).await?;
        if role.is_template {
            return Err(domain::role::RoleError::CannotAssignTemplate.into());
        }
        if let Some(role_org) = role.organization_id {
            let perms: BTreeSet<Permission> = role.permissions.iter().copied().collect();
            state
                .authorization_service
                .require_superset(user.caller(), &perms, role_org)
                .await?;
        }
    }
    let created = state.user_service.register(entity).await?;
    tracing::info!(
        actor.id = %user.id,
        user.id = %created.user.id,
        organization.id = %organization_id,
        "user registered"
    );
    Ok((
        StatusCode::CREATED,
        [(header::CACHE_CONTROL, "no-store")],
        Json(UserRegisterResponse {
            user: (&created.user).into(),
            initial_password: created.initial_password.expose_secret().to_owned(),
        }),
    ))
}

#[utoipa::path(put, path = "/users/{user_id}", tag = "Users",
    operation_id = "updateUser",
    summary = "Replace a user's profile data",
    description = "Replace-style update of the app-owned user profile. Requires user:update in the target user's organization.",
    params(("user_id" = Uuid, Path, description = "User id")),
    request_body = UserUpdateRequest,
    responses(
        (status = 200, description = "Updated user", body = UserResponse),
        (status = 400, description = "Invalid input", body = ErrorBody),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 404, description = "User not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn update_user(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(user_id): Path<Uuid>,
    Json(req): Json<UserUpdateRequest>,
) -> Result<Json<UserResponse>, ServiceError> {
    let permission = Permission::new(ResourceKey::USER, Action::Update);
    match state.user_service.organization_of(user_id).await? {
        Some(org) => {
            state
                .authorization_service
                .require(user.caller(), permission, org)
                .await?
        }
        // organization_id is NOT NULL once a profile row exists, so this is not
        // a "legacy null org" case; it's a target with no user_profiles row at
        // all (e.g. never given an organization). Nothing to scope against, so
        // fall back to requiring user:update anywhere in the caller's scope.
        None => {
            let ctx = state
                .authorization_service
                .context_for(user.caller())
                .await?;
            if !ctx.allows_anywhere(permission) {
                return Err(AuthError::Forbidden.into());
            }
        }
    }
    let profile = req.try_into_profile(user_id)?;
    let updated = state.user_service.update_profile(profile).await?;
    Ok(Json((&updated).into()))
}

#[utoipa::path(get, path = "/users/{user_id}/roles", tag = "Users",
    operation_id = "listUserRoles",
    summary = "List a user's assigned roles",
    description = "Requires user:read in the target user's organization.",
    params(("user_id" = Uuid, Path, description = "User id")),
    responses(
        (status = 200, description = "The user's roles", body = Vec<RoleResponse>),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(user.id = %user_id))]
pub async fn list_user_roles(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(user_id): Path<Uuid>,
) -> Result<Json<Vec<RoleResponse>>, ServiceError> {
    let permission = Permission::new(ResourceKey::USER, Action::Read);
    match state.user_service.organization_of(user_id).await? {
        Some(org) => {
            state
                .authorization_service
                .require(user.caller(), permission, org)
                .await?
        }
        // organization_id is NOT NULL once a profile row exists, so this is not
        // a "legacy null org" case; it's a target with no user_profiles row at
        // all (e.g. never given an organization). Nothing to scope against, so
        // fall back to requiring user:read anywhere in the caller's scope.
        None => {
            let ctx = state
                .authorization_service
                .context_for(user.caller())
                .await?;
            if !ctx.allows_anywhere(permission) {
                return Err(AuthError::Forbidden.into());
            }
        }
    }
    let views = state.role_service.roles_of_user(user_id).await?;
    Ok(Json(views.iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = "/users/{user_id}/roles", tag = "Users",
    operation_id = "assignUserRole",
    summary = "Assign a role to a user",
    description = "Assigns a role to a user. Requires user:update in the role's organization, plus a permission set that does not exceed the caller's own grants. The role's organization must match the target user's organization. Changes to one's own roles are rejected.",
    params(("user_id" = Uuid, Path, description = "User id")),
    request_body = AssignRoleRequest,
    responses(
        (status = 201, description = "Role assigned", body = RoleResponse),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 404, description = "Role not found", body = ErrorBody),
        (status = 409, description = "Role is a template and cannot be assigned, or attempting to change your own roles (codes `conflict.role_template_not_assignable`, `conflict.cannot_change_own_access`)", body = ErrorBody),
        (status = 422, description = "The role's organization does not match the target user's organization (code `organization_mismatch.role_vs_user`)", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(user.id = %user_id))]
pub async fn assign_user_role(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(user_id): Path<Uuid>,
    Json(req): Json<AssignRoleRequest>,
) -> Result<(StatusCode, Json<RoleResponse>), ServiceError> {
    let role_id = Id::new(req.role_id);
    let role = state.role_service.by_id(role_id).await?;
    if let Some(role_org) = role.organization_id {
        let perms: BTreeSet<Permission> = role.permissions.iter().copied().collect();
        state
            .authorization_service
            .require(
                user.caller(),
                Permission::new(ResourceKey::USER, Action::Update),
                role_org,
            )
            .await?;
        state
            .authorization_service
            .require_superset(user.caller(), &perms, role_org)
            .await?;
        // A role grants its permissions for its owning organization plus that
        // organization's whole subtree. Assigning a role owned by a different
        // (e.g. parent) organization would hand the target rights over that
        // organization's entire subtree, so the role's org and the target's
        // org must match; a target with no organization has nothing to match.
        if state.user_service.organization_of(user_id).await? != Some(role_org) {
            return Err(OrganizationMismatch::RoleVsUser.into());
        }
    }
    // Template roles skip the permission checks above, so the authorization
    // guard is not guaranteed to have run — do not assume 403 is returned before 409.
    ensure_not_self(user.id, user_id)?;
    state.role_service.assign(user_id, role_id).await?;
    Ok((StatusCode::CREATED, Json((&role).into())))
}

#[utoipa::path(delete, path = "/users/{user_id}/roles/{role_id}", tag = "Users",
    operation_id = "revokeUserRole",
    summary = "Revoke a role from a user",
    description = "Revokes a role from a user. Requires user:update in the role's organization. Changes to one's own roles are rejected.",
    params(
        ("user_id" = Uuid, Path, description = "User id"),
        ("role_id" = Uuid, Path, description = "Role id"),
    ),
    responses(
        (status = 204, description = "Role revoked"),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 404, description = "Role not found", body = ErrorBody),
        (status = 409, description = "Attempting to change your own roles (code `conflict.cannot_change_own_access`)", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(user.id = %user_id))]
pub async fn revoke_user_role(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path((user_id, role_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ServiceError> {
    let role_id = Id::new(role_id);
    let role = state.role_service.by_id(role_id).await?;
    if let Some(role_org) = role.organization_id {
        state
            .authorization_service
            .require(
                user.caller(),
                Permission::new(ResourceKey::USER, Action::Update),
                role_org,
            )
            .await?;
    }
    // Template roles skip the permission checks above, so the authorization
    // guard is not guaranteed to have run — do not assume 403 is returned before 409.
    ensure_not_self(user.id, user_id)?;
    state.role_service.revoke(user_id, role_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(patch, path = "/users/{user_id}/organization", tag = "Users",
    operation_id = "setUserOrganization",
    summary = "Set a user's organization",
    description = "Moves the user into the given organization. Requires user:update in the target organization and, where the user already belongs to one, in their current organization. Changes to one's own organization membership are rejected.",
    params(("user_id" = Uuid, Path, description = "User id")),
    request_body = SetOrganizationRequest,
    responses(
        (status = 200, description = "Updated user", body = UserResponse),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden", body = ErrorBody),
        (status = 409, description = "Attempting to change your own organization (code `conflict.cannot_change_own_access`)", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(user.id = %user_id))]
pub async fn set_user_organization(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path(user_id): Path<Uuid>,
    Json(req): Json<SetOrganizationRequest>,
) -> Result<Json<UserResponse>, ServiceError> {
    let org = Id::new(req.organization_id);
    let permission = Permission::new(ResourceKey::USER, Action::Update);
    state
        .authorization_service
        .require(user.caller(), permission, org)
        .await?;
    // Moving a member also takes them out of their current organization.
    if let Some(current) = state
        .user_service
        .organization_of(user_id)
        .await?
        .filter(|current| *current != org)
    {
        state
            .authorization_service
            .require(user.caller(), permission, current)
            .await?;
    }
    ensure_not_self(user.id, user_id)?;
    let updated = state.user_service.set_organization(user_id, org).await?;
    Ok(Json((&updated).into()))
}
