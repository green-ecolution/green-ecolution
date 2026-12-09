//! Inventory test module `stock`: items other modules build on. It plays an
//! inventory's domain crate too, so the port [`StockItems`] lives here.

use std::{collections::HashMap, future::Future, pin::Pin, sync::Arc};

use axum::{extract::State, http::StatusCode};
use domain::{
    Id, RepositoryError,
    authorization::{Action, Permission, ResourceKey},
    module::{ModuleKey, ModuleKind},
    organization::Organization,
    shared::coordinates::Coordinate,
    target::{TargetCatalog, TargetError, TargetKindSpec, TargetPurpose, TargetRef},
};
use module_kit::{
    access::ObjectAccess,
    error::ServiceError,
    http::{
        auth::AuthUserExtractor,
        dto::SortOrderParam,
        extractors::{Json, Path, Query},
        objects::BboxQuery,
        pagination::PaginationParams,
    },
    lifecycle::ObjectLifecycle,
    list::{
        ListSort, ListSpec, Predicate, SortColumns,
        contributed::{ContributedFilterParams, ObjectFilters},
        contributed_sort::ObjectSorts,
    },
    module::{Module, ModuleBuildError, ModuleContext, ModuleRoutes, ModuleRuntime},
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, QueryBuilder, migrate::Migrator};
use utoipa::PartialSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::db;

pub const STOCK: &str = "stock";
pub const ITEM_KIND: &str = "item";
pub const STOCK_ITEM: ResourceKey = ResourceKey::declare("stock_item");
static MIGRATOR: Migrator = sqlx::migrate!("stock_module/migrations");

type Write = Pin<Box<dyn Future<Output = Result<(), ServiceError>> + Send>>;

#[derive(Debug, Clone, PartialEq)]
pub struct StockItem {
    pub id: Uuid,
    pub organization_id: Id<Organization>,
    pub number: String,
}

/// What the tasks built on `stock` may ask of it.
#[async_trait::async_trait]
pub trait StockItems: Send + Sync {
    /// Unknown ids are left out.
    async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StockItem>, ServiceError>;

    /// Moves an item for the task holding this port, which is not asked about
    /// its own move.
    async fn transfer(&self, id: Uuid, to: Id<Organization>) -> Result<(), ServiceError>;
}

/// An inventory with one object kind, `item`, that accepts sensors and comments.
pub struct StockModule;

impl Module for StockModule {
    fn kind(&self) -> ModuleKind {
        ModuleKind::Inventory
    }

    fn key(&self) -> ModuleKey {
        ModuleKey::new(STOCK).expect("valid key")
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn resources(&self) -> &'static [ResourceKey] {
        &[STOCK_ITEM]
    }

    fn openapi(&self) -> utoipa::openapi::OpenApi {
        let mut api = routes().into_openapi();
        api.merge(public_routes().into_openapi());
        api
    }

    fn migrations(&self) -> Vec<sqlx::migrate::Migration> {
        MIGRATOR.iter().cloned().collect()
    }

    fn owned_tables(&self) -> &'static [&'static str] {
        &["stock_items"]
    }

    fn build(&self, ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let state = Arc::new(StockState {
            pool: ctx.pool.clone(),
            items: ctx.object_access(STOCK_ITEM),
            filters: ctx.object_filters(ITEM_KIND)?,
            sorts: ctx.object_sorts(ITEM_KIND)?,
            lifecycle: ctx.lifecycle.clone(),
        });
        let mut runtime = ModuleRuntime::new(ModuleRoutes {
            public: public_routes(),
            protected: routes().with_state(state),
        });
        runtime.targets = Some(Arc::new(ItemCatalog {
            pool: ctx.pool.clone(),
        }));
        let (pool, lifecycle) = (ctx.pool.clone(), ctx.lifecycle.clone());
        runtime.provide_for::<dyn StockItems>(move |consumer| {
            Arc::new(PgStockItems {
                pool: pool.clone(),
                lifecycle: lifecycle.clone(),
                consumer: consumer.clone(),
            })
        });
        Ok(runtime)
    }
}

fn target(id: Uuid) -> TargetRef {
    TargetRef::new(STOCK, ITEM_KIND, id).expect("static keys are valid")
}

async fn owner_of(pool: &PgPool, id: Uuid) -> Result<Id<Organization>, ServiceError> {
    sqlx::query_scalar("SELECT organization_id FROM stock_items WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(db)?
        .map(Id::new)
        .ok_or(ServiceError::Repository(RepositoryError::NotFound))
}

fn moving(pool: &PgPool, id: Uuid, to: Id<Organization>) -> impl FnOnce() -> Write + Send {
    let pool = pool.clone();
    move || {
        Box::pin(async move {
            sqlx::query("UPDATE stock_items SET organization_id = $2 WHERE id = $1")
                .bind(id)
                .bind(to.value())
                .execute(&pool)
                .await
                .map(drop)
                .map_err(db)
        })
    }
}

struct PgStockItems {
    pool: PgPool,
    lifecycle: ObjectLifecycle,
    consumer: ModuleKey,
}

#[async_trait::async_trait]
impl StockItems for PgStockItems {
    async fn by_ids(&self, ids: &[Uuid]) -> Result<Vec<StockItem>, ServiceError> {
        let rows: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
            "SELECT id, organization_id, number FROM stock_items WHERE id = ANY($1) ORDER BY number",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        Ok(rows
            .into_iter()
            .map(|(id, organization_id, number)| StockItem {
                id,
                organization_id: Id::new(organization_id),
                number,
            })
            .collect())
    }

    async fn transfer(&self, id: Uuid, to: Id<Organization>) -> Result<(), ServiceError> {
        let owner = owner_of(&self.pool, id).await?;
        self.lifecycle
            .transfer(
                &target(id),
                owner,
                to,
                Some(&self.consumer),
                moving(&self.pool, id, to),
            )
            .await
    }
}

struct StockState {
    pool: PgPool,
    items: ObjectAccess,
    filters: ObjectFilters,
    sorts: ObjectSorts,
    lifecycle: ObjectLifecycle,
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
enum ItemSort {
    Number,
}

const ITEM_SORT_COLUMNS: SortColumns = &[("number", &["x.number"])];

#[derive(Deserialize, utoipa::IntoParams)]
struct ItemSortParams {
    /// The item's own `number` or a task's `<task key>.<name>`.
    #[param(nullable, schema_with = ListSort::<ItemSort>::schema)]
    sort: Option<ListSort<ItemSort>>,
    #[param(nullable, inline)]
    order: Option<SortOrderParam>,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct CreateItem {
    #[serde(default)]
    organization_id: Option<Uuid>,
    number: String,
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
struct Item {
    id: Uuid,
    organization_id: Uuid,
    number: String,
}

#[derive(Serialize, utoipa::ToSchema)]
struct ItemPage {
    items: Vec<Item>,
    total: u64,
    total_unfiltered: u64,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
struct Marker {
    id: Uuid,
    latitude: f64,
    longitude: f64,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct TransferItem {
    organization_id: Uuid,
}

#[utoipa::path(post, path = "", request_body = CreateItem, responses((status = 201, body = Item)))]
async fn create_item(
    State(state): State<Arc<StockState>>,
    user: AuthUserExtractor,
    Json(req): Json<CreateItem>,
) -> Result<(StatusCode, Json<Item>), ServiceError> {
    let org = state
        .items
        .create(user.caller(), req.organization_id)
        .await?;
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO stock_items (id, organization_id, number, latitude, longitude)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(org.value())
    .bind(&req.number)
    .bind(req.latitude)
    .bind(req.longitude)
    .execute(&state.pool)
    .await
    .map_err(db)?;
    Ok((
        StatusCode::CREATED,
        Json(Item {
            id,
            organization_id: org.value(),
            number: req.number,
        }),
    ))
}

#[utoipa::path(get, path = "", params(PaginationParams, ItemSortParams), responses((status = 200, body = ItemPage)))]
async fn list_items(
    State(state): State<Arc<StockState>>,
    user: AuthUserExtractor,
    Query(page): Query<PaginationParams>,
    Query(sorting): Query<ItemSortParams>,
    contributed: ContributedFilterParams,
) -> Result<Json<ItemPage>, ServiceError> {
    let orgs = state
        .items
        .list(user.caller())
        .await?
        .into_raw_ids()
        .unwrap_or_default();
    if orgs.is_empty() {
        return Ok(Json(ItemPage {
            items: Vec::new(),
            total: 0,
            total_unfiltered: 0,
        }));
    }
    let applied = state
        .filters
        .resolve(user.caller(), read(), &contributed)
        .await?;
    let descending = matches!(sorting.order, Some(SortOrderParam::Desc));
    let spec = ListSpec::new("stock_items x", "x.id")
        .scope(Predicate::any_of("x.organization_id", orgs))
        .contributed("x.id", "x.organization_id", applied)
        .tiebreak("x.number")
        .page((&page).into());
    let spec = match sorting.sort {
        None => spec,
        Some(ListSort::Own(ItemSort::Number)) => spec.sort("number", descending, ITEM_SORT_COLUMNS),
        Some(ListSort::Contributed(key)) => {
            let applied = state.sorts.resolve(user.caller(), read(), &key).await?;
            spec.contributed_sort("x.id", "x.organization_id", applied, descending)
        }
    };
    let found = spec
        .fetch::<Item>(&state.pool, "x.id, x.organization_id, x.number")
        .await?;
    Ok(Json(ItemPage {
        items: found.page.items,
        total: found.page.total,
        total_unfiltered: found.total_unfiltered,
    }))
}

#[utoipa::path(get, path = "/markers", params(BboxQuery), responses((status = 200, body = Vec<Marker>)))]
async fn item_markers(
    State(state): State<Arc<StockState>>,
    user: AuthUserExtractor,
    Query(query): Query<BboxQuery>,
    contributed: ContributedFilterParams,
) -> Result<Json<Vec<Marker>>, ServiceError> {
    let bbox = query.parse()?;
    let orgs = state
        .items
        .list(user.caller())
        .await?
        .into_raw_ids()
        .unwrap_or_default();
    if orgs.is_empty() {
        return Ok(Json(Vec::new()));
    }
    let applied = state
        .filters
        .resolve(user.caller(), read(), &contributed)
        .await?;
    let mut qb: QueryBuilder<'_, Postgres> = QueryBuilder::new(
        "SELECT x.id, x.latitude, x.longitude FROM stock_items x WHERE x.organization_id = ANY(",
    );
    qb.push_bind(orgs)
        .push(") AND x.latitude BETWEEN ")
        .push_bind(bbox.sw_lat())
        .push(" AND ")
        .push_bind(bbox.ne_lat())
        .push(" AND x.longitude BETWEEN ")
        .push_bind(bbox.sw_lng())
        .push(" AND ")
        .push_bind(bbox.ne_lng());
    applied.push_where(&mut qb, "x.id", "x.organization_id");
    let markers = qb
        .build_query_as::<Marker>()
        .fetch_all(&state.pool)
        .await
        .map_err(db)?;
    Ok(Json(markers))
}

#[utoipa::path(get, path = "/{id}", params(("id" = Uuid, Path)), responses((status = 200, body = Item)))]
async fn get_item(
    State(state): State<Arc<StockState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
) -> Result<Json<Item>, ServiceError> {
    let owner = owner_of(&state.pool, id).await?;
    state.items.read(user.caller(), owner).await?;
    let item = sqlx::query_as::<_, Item>(
        "SELECT id, organization_id, number FROM stock_items WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .map_err(db)?;
    Ok(Json(item))
}

/// Public, so a test can prove module routes outside the auth layer stay reachable.
#[utoipa::path(get, path = "/kinds", responses((status = 200, body = Vec<String>)))]
async fn item_kinds() -> Json<Vec<&'static str>> {
    Json(vec![ITEM_KIND])
}

#[utoipa::path(delete, path = "/{id}", params(("id" = Uuid, Path)), responses((status = 204)))]
async fn delete_item(
    State(state): State<Arc<StockState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    let owner = owner_of(&state.pool, id).await?;
    state.items.delete(user.caller(), owner).await?;
    let pool = state.pool.clone();
    state
        .lifecycle
        .delete(&target(id), owner, None, move || async move {
            sqlx::query("DELETE FROM stock_items WHERE id = $1")
                .bind(id)
                .execute(&pool)
                .await
                .map(drop)
                .map_err(db)
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(patch, path = "/{id}/organization", params(("id" = Uuid, Path)), request_body = TransferItem, responses((status = 204)))]
async fn transfer_item(
    State(state): State<Arc<StockState>>,
    user: AuthUserExtractor,
    Path(id): Path<Uuid>,
    Json(req): Json<TransferItem>,
) -> Result<StatusCode, ServiceError> {
    let owner = owner_of(&state.pool, id).await?;
    let to = Id::new(req.organization_id);
    state.items.transfer(user.caller(), owner, to).await?;
    state
        .lifecycle
        .transfer(&target(id), owner, to, None, moving(&state.pool, id, to))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

fn read() -> Permission {
    Permission::new(STOCK_ITEM, Action::Read)
}

fn routes() -> OpenApiRouter<Arc<StockState>> {
    OpenApiRouter::new()
        .routes(routes!(create_item, list_items))
        .routes(routes!(item_markers))
        .routes(routes!(get_item, delete_item))
        .routes(routes!(transfer_item))
}

fn public_routes() -> OpenApiRouter {
    OpenApiRouter::new().routes(routes!(item_kinds))
}

const ITEM_KINDS: [TargetKindSpec; 1] = [TargetKindSpec {
    kind: ITEM_KIND,
    accepts_sensors: true,
    commentable: true,
    resource: STOCK_ITEM,
}];

/// Items as targets, so the core frees an item's sensor and comments with it.
struct ItemCatalog {
    pool: PgPool,
}

impl ItemCatalog {
    fn ids(targets: &[TargetRef]) -> Vec<Uuid> {
        targets
            .iter()
            .filter(|t| t.module.as_str() == STOCK && t.kind.as_str() == ITEM_KIND)
            .map(|t| t.id)
            .collect()
    }
}

#[async_trait::async_trait]
impl TargetCatalog for ItemCatalog {
    fn kinds(&self) -> &'static [TargetKindSpec] {
        &ITEM_KINDS
    }

    async fn admit(
        &self,
        target: &TargetRef,
        _purpose: TargetPurpose,
    ) -> Result<Id<Organization>, TargetError> {
        if target.kind.as_str() != ITEM_KIND {
            return Err(TargetError::NotFound);
        }
        let org: Option<Uuid> =
            sqlx::query_scalar("SELECT organization_id FROM stock_items WHERE id = $1")
                .bind(target.id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| TargetError::Repository(e.into()))?;
        org.map(Id::new).ok_or(TargetError::NotFound)
    }

    async fn locate(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, Coordinate>, RepositoryError> {
        let rows: Vec<(Uuid, f64, f64)> = sqlx::query_as(
            "SELECT id, latitude, longitude FROM stock_items
             WHERE id = ANY($1) AND latitude IS NOT NULL AND longitude IS NOT NULL",
        )
        .bind(Self::ids(targets))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|(id, lat, lng)| Ok((target(id), Coordinate::new(lat, lng)?)))
            .collect()
    }

    async fn label(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, String>, RepositoryError> {
        let rows: Vec<(Uuid, String)> =
            sqlx::query_as("SELECT id, number FROM stock_items WHERE id = ANY($1)")
                .bind(Self::ids(targets))
                .fetch_all(&self.pool)
                .await?;
        Ok(rows
            .into_iter()
            .map(|(id, number)| (target(id), number))
            .collect())
    }
}
