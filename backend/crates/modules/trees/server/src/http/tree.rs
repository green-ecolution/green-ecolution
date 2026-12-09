use std::sync::Arc;

use axum::{extract::State, http::StatusCode};
use chrono::Utc;
use utoipa_axum::{router::OpenApiRouter, routes};

use domain::{
    Id,
    authorization::{Action, Permission},
    sensor::SensorId,
    shared::{
        coordinates::Coordinate, distance::Distance, pagination::Pagination, sort::SortDirection,
    },
};
use module_kit::{
    error::{Malformed, ServiceError},
    http::{
        auth::AuthUserExtractor,
        dto::{ListResponse, SortOrderParam, TransferRequest},
        error::ErrorBody,
        extractors::{Json, Path, Query},
        responses::{
            CreateResponses, DeleteResponses, ListResponses, ReadResponses, TransferResponses,
            UpdateResponses,
        },
        sensor::resolve_sensors_by_str_ids,
    },
    list::{ListSort, contributed::ContributedFilterParams},
};
use trees_domain::{
    planting_year::PlantingYear,
    tree::{TreeSearchQuery, TreeSort, TreeSortField, TreeView},
};

use super::{
    dto::{
        NearestTreeListResponse, NearestTreeParams, TreeCreateRequest, TreeListParams,
        TreeMarkerListResponse, TreeMarkerQueryParams, TreeMarkerResponse, TreeResponse,
        TreeUpdateRequest, TreeWithDistanceResponse,
    },
    state::TreesHttpState,
};
use crate::{resources::TREE, service::tree_service::ContributedOrder};

pub fn routes() -> OpenApiRouter<Arc<TreesHttpState>> {
    OpenApiRouter::new()
        .routes(routes!(list_trees, create_tree))
        .routes(routes!(list_planting_years))
        .routes(routes!(list_tree_markers))
        .routes(routes!(get_nearest_trees))
        .routes(routes!(get_tree, update_tree, delete_tree))
        .routes(routes!(transfer_tree))
}

const TREE_LIST_Q_MAX_LEN: usize = 100;

fn read() -> Permission {
    Permission::new(TREE, Action::Read)
}

/// A lookup, not a write: rows predating the lower bound must stay filterable.
fn planting_years(years: Vec<i32>) -> Vec<PlantingYear> {
    years
        .into_iter()
        .map(|y| PlantingYear::reconstitute(y as u32))
        .collect()
}

async fn sensor_of(
    state: &TreesHttpState,
    tree: &TreeView,
) -> Result<Option<domain::sensor::SensorView>, ServiceError> {
    match tree.sensor_id.as_deref() {
        Some(sid) => Ok(Some(state.sensors.view_by_id(&SensorId::new(sid)?).await?)),
        None => Ok(None),
    }
}

#[utoipa::path(get, path = "/trees", tag = "Trees",
    operation_id = "listTrees",
    summary = "List all trees",
    description = "Returns a paginated list of the trees visible to the caller in organizations where the trees module is active, with their sensor. \
                   Optional `q` case-insensitively filters by tree number or species; `has_sensor` and the repeatable `planting_year` narrow the result. \
                   `sort` takes `number`, `species`, `planting_year` or a sort a task module contributes (`<module>.<name>`); `order` is `asc` or `desc`; the default is number ascending. \
                   Task modules built on trees add filters as `<module>.<name>` parameters.",
    params(TreeListParams),
    responses(
        (status = 200, description = "Paginated list of trees", body = ListResponse<TreeResponse>),
        ListResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(query.len = tracing::field::Empty))]
pub async fn list_trees(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
    Query(params): Query<TreeListParams>,
    contributed: ContributedFilterParams,
) -> Result<Json<ListResponse<TreeResponse>>, ServiceError> {
    let pagination = Pagination::new(params.page, params.per_page);

    let q = params
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if let Some(ref qv) = q {
        if qv.chars().count() > TREE_LIST_Q_MAX_LEN {
            return Err(ServiceError::InvalidInput(format!(
                "q must be at most {TREE_LIST_Q_MAX_LEN} characters"
            )));
        }
        tracing::Span::current().record("query.len", qv.chars().count());
    }

    let visible = state.trees_access.list(user.caller()).await?;
    let filters = state
        .filters
        .resolve(user.caller(), read(), &contributed)
        .await?;
    let descending = matches!(params.order, Some(SortOrderParam::Desc));
    let (field, order) = match params.sort {
        None => (TreeSortField::default(), None),
        Some(ListSort::Own(own)) => (own.into(), None),
        Some(ListSort::Contributed(key)) => (
            TreeSortField::default(),
            Some(ContributedOrder {
                sort: state.sorts.resolve(user.caller(), read(), &key).await?,
                descending,
            }),
        ),
    };
    let query = TreeSearchQuery {
        q,
        has_sensor: params.has_sensor,
        planting_years: planting_years(params.planting_year),
        sort: TreeSort {
            field,
            direction: params.order.map(SortDirection::from).unwrap_or_default(),
        },
        visible,
        ..TreeSearchQuery::default()
    };

    let result = state.trees.list(query, filters, order, pagination).await?;

    let sensor_map = resolve_sensors_by_str_ids(
        &*state.sensors,
        result
            .page
            .items
            .iter()
            .filter_map(|t| t.sensor_id.as_deref()),
    )
    .await?;

    let response = ListResponse::from_page_with(result.page, &pagination, |tree: &TreeView| {
        let sensor = tree.sensor_id.as_deref().and_then(|id| sensor_map.get(id));
        TreeResponse::from((tree, sensor))
    })
    .with_total_unfiltered(result.total_unfiltered);
    Ok(Json(response))
}

#[utoipa::path(get, path = "/trees/{tree_id}", tag = "Trees",
    operation_id = "getTree",
    summary = "Get a tree by ID",
    description = "Returns a single tree by its ID, including its sensor.",
    params(("tree_id" = uuid::Uuid, Path, description = "Tree ID")),
    responses(
        (status = 200, description = "Tree found", body = TreeResponse),
        ReadResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(tree.id = %id))]
pub async fn get_tree(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
) -> Result<Json<TreeResponse>, ServiceError> {
    let tree = state.trees.get(Id::new(id)).await?;
    state
        .trees_access
        .read(user.caller(), Id::new(tree.organization_id))
        .await?;
    let sensor = sensor_of(&state, &tree).await?;
    Ok(Json(TreeResponse::from((&tree, sensor.as_ref()))))
}

#[utoipa::path(post, path = "/trees", tag = "Trees",
    operation_id = "createTree",
    summary = "Create a new tree",
    description = "Creates a tree in `organization_id`, or in the caller's own organization when none is given. A sensor is attached through the sensor endpoints once the tree exists.",
    request_body = TreeCreateRequest,
    responses(
        (status = 201, description = "Tree created", body = TreeResponse),
        CreateResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn create_tree(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
    Json(entity): Json<TreeCreateRequest>,
) -> Result<(StatusCode, Json<TreeResponse>), ServiceError> {
    let org = state
        .trees_access
        .create(user.caller(), entity.organization_id)
        .await?;
    let view = state.trees.create(entity.into_draft(org)?).await?;
    Ok((StatusCode::CREATED, Json(TreeResponse::from((&view, None)))))
}

#[utoipa::path(put, path = "/trees/{tree_id}", tag = "Trees",
    operation_id = "updateTree",
    summary = "Update a tree",
    description = "Performs a full replacement update of a tree's master data by its ID.",
    params(("tree_id" = uuid::Uuid, Path, description = "Tree ID")),
    request_body = TreeUpdateRequest,
    responses(
        (status = 200, description = "Tree updated", body = TreeResponse),
        UpdateResponses,
        (status = 422, description = "Malformed body, or the planting year moves into the future while a sensor measures the tree (code `trees.tree.not_yet_planted`)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(tree.id = %id))]
pub async fn update_tree(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
    Json(entity): Json<TreeUpdateRequest>,
) -> Result<Json<TreeResponse>, ServiceError> {
    let current = state.trees.get(Id::new(id)).await?;
    state
        .trees_access
        .update(user.caller(), Id::new(current.organization_id))
        .await?;
    let draft = entity.into_draft(Id::new(current.organization_id))?;
    let view = state.trees.replace(Id::new(id), draft, Utc::now()).await?;
    let sensor = sensor_of(&state, &view).await?;
    Ok(Json(TreeResponse::from((&view, sensor.as_ref()))))
}

#[utoipa::path(delete, path = "/trees/{tree_id}", tag = "Trees",
    operation_id = "deleteTree",
    summary = "Delete a tree",
    description = "Permanently deletes a tree by its ID; an attached sensor is released.",
    params(("tree_id" = uuid::Uuid, Path, description = "Tree ID")),
    responses(
        (status = 204, description = "Tree deleted"),
        DeleteResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(tree.id = %id))]
pub async fn delete_tree(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
) -> Result<StatusCode, ServiceError> {
    let current = state.trees.get(Id::new(id)).await?;
    state
        .trees_access
        .delete(user.caller(), Id::new(current.organization_id))
        .await?;
    state.trees.delete(Id::new(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/trees/planting-years", tag = "Trees",
    operation_id = "listPlantingYears",
    summary = "List distinct planting years",
    description = "Returns the distinct planting years of the trees visible to the caller.",
    responses(
        (status = 200, description = "List of distinct planting years", body = Vec<i32>),
        ListResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_planting_years(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
) -> Result<Json<Vec<i32>>, ServiceError> {
    let visible = state.trees_access.list(user.caller()).await?;
    let years = state.trees.planting_years(visible).await?;
    Ok(Json(years.into_iter().map(|y| y.year() as i32).collect()))
}

#[utoipa::path(get, path = "/trees/nearest", tag = "Trees",
    operation_id = "getNearestTrees",
    summary = "Get nearest trees",
    description = "Finds trees closest to a given coordinate.",
    params(NearestTreeParams),
    responses(
        (status = 200, description = "Nearest trees", body = NearestTreeListResponse),
        ListResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn get_nearest_trees(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
    Query(params): Query<NearestTreeParams>,
) -> Result<Json<NearestTreeListResponse>, ServiceError> {
    let limits = state.nearest_limits;
    let coord = Coordinate::new(params.lat, params.lng)?;
    let radius = Distance::new(limits.max_radius_meters)?;
    let limit = params
        .limit
        .map(|l| l.min(u32::MAX as u64) as u32)
        .filter(|&l| l > 0)
        .unwrap_or(limits.default_limit)
        .min(limits.max_limit);

    let visible = state.trees_access.list(user.caller()).await?;
    let results = state.trees.nearest(coord, radius, limit, visible).await?;

    let sensor_map = resolve_sensors_by_str_ids(
        &*state.sensors,
        results.iter().filter_map(|t| t.tree.sensor_id.as_deref()),
    )
    .await?;
    let data = results
        .iter()
        .map(|t| {
            let sensor = t
                .tree
                .sensor_id
                .as_deref()
                .and_then(|id| sensor_map.get(id));
            TreeWithDistanceResponse {
                tree: TreeResponse::from((&t.tree, sensor)),
                distance_meters: t.distance.meters(),
            }
        })
        .collect();
    Ok(Json(NearestTreeListResponse { data }))
}

#[utoipa::path(get, path = "/trees/markers", tag = "Trees",
    operation_id = "listTreeMarkers",
    summary = "List tree markers in a bounding box",
    description = "Returns minimal tree markers (id, lat, lng, number, has_sensor, organization) \
                   intersecting the given bounding box. Optional filter parameters narrow the result; \
                   task modules built on trees add filters as `<module>.<name>` parameters. \
                   Not paginated — the bounding box bounds the result.",
    params(TreeMarkerQueryParams),
    responses(
        (status = 200, description = "Marker list", body = TreeMarkerListResponse),
        ListResponses,
    )
)]
#[tracing::instrument(level = "info", skip_all)]
pub async fn list_tree_markers(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
    Query(params): Query<TreeMarkerQueryParams>,
    contributed: ContributedFilterParams,
) -> Result<Json<TreeMarkerListResponse>, ServiceError> {
    let bbox = params
        .parse_bbox()
        .map_err(|detail| ServiceError::Malformed {
            kind: Malformed::BoundingBox,
            detail,
        })?;
    let visible = state.trees_access.list(user.caller()).await?;
    let filters = state
        .filters
        .resolve(user.caller(), read(), &contributed)
        .await?;
    let query = TreeSearchQuery {
        planting_years: planting_years(params.planting_year),
        bbox: Some(bbox),
        organization_id: params.organization_id.map(Id::new),
        visible,
        ..Default::default()
    };
    let markers = state.trees.markers(query, filters).await?;
    let data = markers.iter().map(TreeMarkerResponse::from).collect();
    Ok(Json(TreeMarkerListResponse { data }))
}

#[utoipa::path(patch, path = "/trees/{tree_id}/organization", tag = "Trees",
    operation_id = "transferTree", summary = "Transfer a tree's ownership to another organization",
    description = "Moves a tree (and any attached sensor) to a different owning organization. \
                   Requires `tree:update` in both the source and target organization. A task \
                   module built on trees may refuse it.",
    params(("tree_id" = uuid::Uuid, Path, description = "Tree ID")),
    request_body = TransferRequest,
    responses(
        (status = 204, description = "Tree transferred"),
        TransferResponses,
        (status = 409, description = "A task module refused the transfer (the refusing module's code)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(tree.id = %id))]
pub async fn transfer_tree(
    State(state): State<Arc<TreesHttpState>>,
    user: AuthUserExtractor,
    Path(id): Path<uuid::Uuid>,
    Json(req): Json<TransferRequest>,
) -> Result<StatusCode, ServiceError> {
    let current = state.trees.get(Id::new(id)).await?;
    state
        .trees_access
        .transfer(
            user.caller(),
            Id::new(current.organization_id),
            Id::new(req.organization_id),
        )
        .await?;
    state
        .trees
        .transfer(Id::new(id), Id::new(req.organization_id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
