//! Task test module `chore`, built on `stock`: crews of items, a state per
//! item, a status filter on the item list, judged per organization, and a
//! sort by due date.

use std::{
    collections::{BTreeSet, HashMap},
    fmt,
    sync::Arc,
};

use axum::{extract::State, http::StatusCode};
use domain::{
    Id, RepositoryError,
    authorization::ResourceKey,
    module::{ModuleKey, ModuleKind},
    organization::Organization,
    shared::error::ValidationError,
    target::{TargetKind, TargetRef},
};
use module_kit::{
    access::ObjectAccess,
    error::{ErrorClass, ModuleError, ModuleErrorKind, ServiceError},
    http::{
        auth::AuthUserExtractor,
        extractors::{Json, Path, Query},
        objects::{BboxQuery, ObjectIdsBody},
    },
    lifecycle::{
        NothingToFinish, ObjectChange, ObjectKindRef, ObjectParticipant, Participation,
        PreparedChange,
    },
    list::{
        contributed::{ObjectFilter, ObjectSubquery},
        contributed_sort::{ObjectSort, ObjectSortSubquery},
    },
    module::{Module, ModuleBuildError, ModuleContext, ModuleRoutes, ModuleRuntime},
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, QueryBuilder, migrate::Migrator};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    db,
    stock::{ITEM_KIND, STOCK, STOCK_ITEM, StockItems},
};

pub const CHORE: &str = "chore";
pub const CHORE_CREW: ResourceKey = ResourceKey::declare("chore_crew");
/// Applies to an organization without its own `late_after_hours`.
pub const DEFAULT_LATE_AFTER_HOURS: i32 = 24;
static MIGRATOR: Migrator = sqlx::migrate!("chore_module/migrations");

/// A task on `stock` items: crews take items, an item in a crew may not leave
/// its organization while chore is active there.
pub struct ChoreModule;

impl Module for ChoreModule {
    fn kind(&self) -> ModuleKind {
        ModuleKind::Task {
            builds_on: Some(ModuleKey::new(STOCK).expect("valid key")),
        }
    }

    fn key(&self) -> ModuleKey {
        ModuleKey::new(CHORE).expect("valid key")
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn resources(&self) -> &'static [ResourceKey] {
        &[CHORE_CREW]
    }

    fn openapi(&self) -> utoipa::openapi::OpenApi {
        routes().into_openapi()
    }

    fn migrations(&self) -> Vec<sqlx::migrate::Migration> {
        MIGRATOR.iter().cloned().collect()
    }

    fn owned_tables(&self) -> &'static [&'static str] {
        &["chore_crews", "chore_item_states", "chore_settings"]
    }

    fn build(&self, ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let state = Arc::new(ChoreState {
            pool: ctx.pool.clone(),
            stock: ctx.port::<dyn StockItems>()?,
            crews: ctx.object_access(CHORE_CREW),
            items: ctx.object_access(STOCK_ITEM),
        });
        let mut runtime = ModuleRuntime::new(ModuleRoutes {
            public: OpenApiRouter::new(),
            protected: routes().with_state(state),
        });
        runtime.participants.push((
            items(),
            Arc::new(CrewParticipant {
                pool: ctx.pool.clone(),
            }),
        ));
        runtime.filters.push((
            items(),
            Arc::new(StatusFilter {
                pool: ctx.pool.clone(),
            }),
        ));
        runtime.sorts.push((items(), Arc::new(DueSort)));
        Ok(runtime)
    }
}

fn items() -> ObjectKindRef {
    ObjectKindRef {
        module: ModuleKey::new(STOCK).expect("valid key"),
        kind: TargetKind::new(ITEM_KIND).expect("valid kind"),
    }
}

#[derive(Debug)]
enum ChoreError {
    Core(ServiceError),
    ItemInCrew,
    ItemElsewhere,
}

impl fmt::Display for ChoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(err) => err.fmt(f),
            Self::ItemInCrew => f.write_str("the item belongs to a crew"),
            Self::ItemElsewhere => {
                f.write_str("the item belongs to another organization than the crew")
            }
        }
    }
}

impl ModuleError for ChoreError {
    fn core(err: ServiceError) -> Self {
        Self::Core(err)
    }

    fn classify(self) -> ErrorClass {
        let (kind, code) = match self {
            Self::Core(inner) => return ErrorClass::Core(inner),
            Self::ItemInCrew => (ModuleErrorKind::Conflict, "chore.item.in_crew"),
            Self::ItemElsewhere => (ModuleErrorKind::Unprocessable, "chore.item.elsewhere"),
        };
        ErrorClass::Own { kind, code }
    }
}

async fn crew_of(pool: &PgPool, item: Uuid) -> Result<Option<Uuid>, ServiceError> {
    Ok(sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT crew_id FROM chore_item_states WHERE item_id = $1",
    )
    .bind(item)
    .fetch_optional(pool)
    .await
    .map_err(db)?
    .flatten())
}

async fn recount(pool: &PgPool, crews: &[Uuid]) -> Result<(), ServiceError> {
    sqlx::query(
        "UPDATE chore_crews c
         SET item_count = (SELECT count(*) FROM chore_item_states s WHERE s.crew_id = c.id)::int
         WHERE c.id = ANY($1)",
    )
    .bind(crews)
    .execute(pool)
    .await
    .map(drop)
    .map_err(db)
}

struct CrewParticipant {
    pool: PgPool,
}

#[async_trait::async_trait]
impl ObjectParticipant for CrewParticipant {
    async fn check(&self, target: &TargetRef, change: &ObjectChange) -> Result<(), ServiceError> {
        match change {
            ObjectChange::Transfer { .. } if crew_of(&self.pool, target.id).await?.is_some() => {
                Err(ChoreError::ItemInCrew.into())
            }
            _ => Ok(()),
        }
    }

    async fn prepare(
        &self,
        target: &TargetRef,
        change: &ObjectChange,
        how: Participation,
    ) -> Result<Box<dyn PreparedChange>, ServiceError> {
        let concerned = match change {
            ObjectChange::Delete => !how.initiated_by_self,
            // While active, the check already refused an item in a crew.
            ObjectChange::Transfer { .. } => !how.active && !how.initiated_by_self,
        };
        if !concerned {
            return Ok(Box::new(NothingToFinish));
        }
        let Some(crew) = crew_of(&self.pool, target.id).await? else {
            return Ok(Box::new(NothingToFinish));
        };
        Ok(match change {
            ObjectChange::Delete => Box::new(Recount {
                pool: self.pool.clone(),
                crew,
            }),
            ObjectChange::Transfer { .. } => Box::new(LeaveCrew {
                pool: self.pool.clone(),
                item: target.id,
                crew,
            }),
        })
    }
}

/// The item's state row went with the item, so only the count is stale.
struct Recount {
    pool: PgPool,
    crew: Uuid,
}

#[async_trait::async_trait]
impl PreparedChange for Recount {
    async fn finish(self: Box<Self>) -> Result<(), ServiceError> {
        recount(&self.pool, &[self.crew]).await
    }
}

/// The item moved while chore was off in its organization, so it may not
/// stay in a crew of the old one.
struct LeaveCrew {
    pool: PgPool,
    item: Uuid,
    crew: Uuid,
}

#[async_trait::async_trait]
impl PreparedChange for LeaveCrew {
    async fn finish(self: Box<Self>) -> Result<(), ServiceError> {
        sqlx::query("UPDATE chore_item_states SET crew_id = NULL WHERE item_id = $1")
            .bind(self.item)
            .execute(&self.pool)
            .await
            .map_err(db)?;
        recount(&self.pool, &[self.crew]).await
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Status {
    Ok,
    Late,
    Unknown,
}

impl Status {
    fn parse(value: &str) -> Result<Self, ServiceError> {
        match value {
            "ok" => Ok(Self::Ok),
            "late" => Ok(Self::Late),
            "unknown" => Ok(Self::Unknown),
            other => Err(ValidationError::InvalidFormat {
                field: "chore.status",
                reason: format!("{other:?} is none of ok, late, unknown"),
            }
            .into()),
        }
    }

    /// Over `s` (the state row, if any) and `r` (the organization's rule).
    fn condition(self) -> &'static str {
        match self {
            Self::Unknown => "s.item_id IS NULL",
            Self::Late => "s.due_at < now() - make_interval(hours => r.late_after_hours)",
            Self::Ok => {
                "(s.item_id IS NOT NULL AND (s.due_at IS NULL \
                 OR s.due_at >= now() - make_interval(hours => r.late_after_hours)))"
            }
        }
    }
}

/// `late` depends on each organization's own threshold, so the rules travel
/// as bound arrays joined on the item's organization.
struct StatusFilter {
    pool: PgPool,
}

#[async_trait::async_trait]
impl ObjectFilter for StatusFilter {
    fn name(&self) -> &'static str {
        "status"
    }

    async fn subquery(
        &self,
        values: &[String],
        orgs: &[Id<Organization>],
    ) -> Result<ObjectSubquery, ServiceError> {
        let wanted = values
            .iter()
            .map(|value| Status::parse(value))
            .collect::<Result<BTreeSet<_>, _>>()?;
        let org_ids: Vec<Uuid> = orgs.iter().map(Id::value).collect();
        let own: HashMap<Uuid, i32> = sqlx::query_as(
            "SELECT organization_id, late_after_hours FROM chore_settings
             WHERE organization_id = ANY($1) AND late_after_hours IS NOT NULL",
        )
        .bind(&org_ids)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?
        .into_iter()
        .collect();
        let hours: Vec<i32> = org_ids
            .iter()
            .map(|org| own.get(org).copied().unwrap_or(DEFAULT_LATE_AFTER_HOURS))
            .collect();
        Ok(ObjectSubquery::new(move |qb| {
            qb.push(
                "SELECT i.id FROM stock_items i \
                 LEFT JOIN chore_item_states s ON s.item_id = i.id \
                 JOIN unnest(",
            )
            .push_bind(org_ids.clone())
            .push("::uuid[], ")
            .push_bind(hours.clone())
            .push(
                "::int[]) AS r(organization_id, late_after_hours) \
                 ON r.organization_id = i.organization_id WHERE FALSE",
            );
            for status in &wanted {
                qb.push(" OR ").push(status.condition());
            }
        }))
    }
}

/// Items without a state row have no due date and sort last.
struct DueSort;

#[async_trait::async_trait]
impl ObjectSort for DueSort {
    fn name(&self) -> &'static str {
        "due"
    }

    async fn subquery(
        &self,
        _orgs: &[Id<Organization>],
    ) -> Result<ObjectSortSubquery, ServiceError> {
        Ok(ObjectSortSubquery::new(|qb| {
            qb.push("SELECT s.item_id AS id, s.due_at AS sort_key FROM chore_item_states s");
        }))
    }
}

struct ChoreState {
    pool: PgPool,
    stock: Arc<dyn StockItems>,
    crews: ObjectAccess,
    /// Items through chore's activation: readable and with chore on.
    items: ObjectAccess,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct CreateCrew {
    #[serde(default)]
    organization_id: Option<Uuid>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct Crew {
    id: Uuid,
    organization_id: Uuid,
    item_count: i32,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct AssignItems {
    item_ids: Vec<Uuid>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct CrewItem {
    id: Uuid,
    number: String,
}

#[derive(Serialize, utoipa::ToSchema)]
struct CrewWithItems {
    id: Uuid,
    organization_id: Uuid,
    item_count: i32,
    items: Vec<CrewItem>,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct TransferCrew {
    organization_id: Uuid,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct SetState {
    status: String,
    /// Relative to now; negative is overdue.
    #[serde(default)]
    due_in_hours: Option<i32>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct ItemState {
    /// `ok`, `late` or `unknown`, judged by the item organization's threshold.
    status: String,
    crew_id: Option<Uuid>,
}

async fn crew_owner(pool: &PgPool, crew: Uuid) -> Result<Id<Organization>, ServiceError> {
    sqlx::query_scalar("SELECT organization_id FROM chore_crews WHERE id = $1")
        .bind(crew)
        .fetch_optional(pool)
        .await
        .map_err(db)?
        .map(Id::new)
        .ok_or(ServiceError::Repository(RepositoryError::NotFound))
}

#[utoipa::path(post, path = "/chore/crews", request_body = CreateCrew, responses((status = 201, body = Crew)))]
async fn create_crew(
    State(state): State<Arc<ChoreState>>,
    user: AuthUserExtractor,
    Json(req): Json<CreateCrew>,
) -> Result<(StatusCode, Json<Crew>), ServiceError> {
    let org = state
        .crews
        .create(user.caller(), req.organization_id)
        .await?;
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO chore_crews (id, organization_id) VALUES ($1, $2)")
        .bind(id)
        .bind(org.value())
        .execute(&state.pool)
        .await
        .map_err(db)?;
    Ok((
        StatusCode::CREATED,
        Json(Crew {
            id,
            organization_id: org.value(),
            item_count: 0,
        }),
    ))
}

/// Replaces the crew's items; the item numbers come through the inventory's port.
#[utoipa::path(put, path = "/chore/crews/{id}/items", params(("id" = Uuid, Path)), request_body = AssignItems, responses((status = 200, body = CrewWithItems)))]
async fn assign_items(
    State(state): State<Arc<ChoreState>>,
    user: AuthUserExtractor,
    Path(crew): Path<Uuid>,
    Json(req): Json<AssignItems>,
) -> Result<Json<CrewWithItems>, ServiceError> {
    let owner = crew_owner(&state.pool, crew).await?;
    state.crews.update(user.caller(), owner).await?;
    let wanted: BTreeSet<Uuid> = req.item_ids.into_iter().collect();
    let ids: Vec<Uuid> = wanted.iter().copied().collect();
    let found = state.stock.by_ids(&ids).await?;
    if found.len() != ids.len() {
        return Err(RepositoryError::NotFound.into());
    }
    if found.iter().any(|item| item.organization_id != owner) {
        return Err(ChoreError::ItemElsewhere.into());
    }

    let mut touched: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT crew_id FROM chore_item_states
         WHERE crew_id IS NOT NULL AND (item_id = ANY($1) OR crew_id = $2)",
    )
    .bind(&ids)
    .bind(crew)
    .fetch_all(&state.pool)
    .await
    .map_err(db)?;
    touched.push(crew);
    let mut tx = state.pool.begin().await.map_err(db)?;
    sqlx::query("UPDATE chore_item_states SET crew_id = NULL WHERE crew_id = $1")
        .bind(crew)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    sqlx::query(
        "INSERT INTO chore_item_states (item_id, crew_id, status)
         SELECT item, $2, 'open' FROM unnest($1::uuid[]) AS item
         ON CONFLICT (item_id) DO UPDATE SET crew_id = EXCLUDED.crew_id",
    )
    .bind(&ids)
    .bind(crew)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    tx.commit().await.map_err(db)?;
    recount(&state.pool, &touched).await?;

    Ok(Json(CrewWithItems {
        id: crew,
        organization_id: owner.value(),
        item_count: i32::try_from(found.len()).unwrap_or(i32::MAX),
        items: found
            .into_iter()
            .map(|item| CrewItem {
                id: item.id,
                number: item.number,
            })
            .collect(),
    }))
}

/// Moves the crew and its items; chore started the item moves, so it is not
/// asked about them.
#[utoipa::path(patch, path = "/chore/crews/{id}/organization", params(("id" = Uuid, Path)), request_body = TransferCrew, responses((status = 204)))]
async fn transfer_crew(
    State(state): State<Arc<ChoreState>>,
    user: AuthUserExtractor,
    Path(crew): Path<Uuid>,
    Json(req): Json<TransferCrew>,
) -> Result<StatusCode, ServiceError> {
    let owner = crew_owner(&state.pool, crew).await?;
    let to = Id::new(req.organization_id);
    state.crews.transfer(user.caller(), owner, to).await?;
    let members: Vec<Uuid> =
        sqlx::query_scalar("SELECT item_id FROM chore_item_states WHERE crew_id = $1")
            .bind(crew)
            .fetch_all(&state.pool)
            .await
            .map_err(db)?;
    for item in members {
        state.stock.transfer(item, to).await?;
    }
    sqlx::query("UPDATE chore_crews SET organization_id = $2 WHERE id = $1")
        .bind(crew)
        .bind(to.value())
        .execute(&state.pool)
        .await
        .map_err(db)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(put, path = "/chore/items/{id}/state", params(("id" = Uuid, Path)), request_body = SetState, responses((status = 204)))]
async fn set_state(
    State(state): State<Arc<ChoreState>>,
    user: AuthUserExtractor,
    Path(item): Path<Uuid>,
    Json(req): Json<SetState>,
) -> Result<StatusCode, ServiceError> {
    let owner = state
        .stock
        .by_ids(&[item])
        .await?
        .into_iter()
        .next()
        .ok_or(ServiceError::Repository(RepositoryError::NotFound))?
        .organization_id;
    state.items.update(user.caller(), owner).await?;
    if req.status.trim().is_empty() {
        return Err(ValidationError::EmptyString {
            field: "chore.status",
        }
        .into());
    }
    sqlx::query(
        "INSERT INTO chore_item_states (item_id, status, due_at)
         VALUES ($1, $2, now() + make_interval(hours => $3))
         ON CONFLICT (item_id) DO UPDATE SET status = EXCLUDED.status, due_at = EXCLUDED.due_at",
    )
    .bind(item)
    .bind(&req.status)
    .bind(req.due_in_hours)
    .execute(&state.pool)
    .await
    .map_err(db)?;
    Ok(StatusCode::NO_CONTENT)
}

/// One statement for every item asked about; items outside the organizations
/// where the caller reads items with chore on are left out.
fn states_query<'a>(orgs: Vec<Uuid>) -> QueryBuilder<'a, Postgres> {
    let mut qb = QueryBuilder::new(
        "SELECT i.id, \
         CASE WHEN s.item_id IS NULL THEN 'unknown' \
         WHEN s.due_at < now() - make_interval(hours => COALESCE(cs.late_after_hours, ",
    );
    qb.push_bind(DEFAULT_LATE_AFTER_HOURS)
        .push(
            ")) THEN 'late' ELSE 'ok' END, s.crew_id \
             FROM stock_items i \
             LEFT JOIN chore_item_states s ON s.item_id = i.id \
             LEFT JOIN chore_settings cs ON cs.organization_id = i.organization_id \
             WHERE i.organization_id = ANY(",
        )
        .push_bind(orgs)
        .push(")");
    qb
}

async fn fetch_states(
    pool: &PgPool,
    mut qb: QueryBuilder<'_, Postgres>,
) -> Result<HashMap<String, ItemState>, ServiceError> {
    let rows: Vec<(Uuid, String, Option<Uuid>)> =
        qb.build_query_as().fetch_all(pool).await.map_err(db)?;
    Ok(rows
        .into_iter()
        .map(|(id, status, crew_id)| (id.to_string(), ItemState { status, crew_id }))
        .collect())
}

async fn visible_orgs(
    state: &ChoreState,
    user: &AuthUserExtractor,
) -> Result<Vec<Uuid>, ServiceError> {
    Ok(state
        .items
        .list(user.caller())
        .await?
        .into_raw_ids()
        .unwrap_or_default())
}

#[utoipa::path(post, path = "/chore/items/states", request_body = ObjectIdsBody, responses((status = 200, body = HashMap<String, ItemState>)))]
async fn states_by_ids(
    State(state): State<Arc<ChoreState>>,
    user: AuthUserExtractor,
    Json(body): Json<ObjectIdsBody>,
) -> Result<Json<HashMap<String, ItemState>>, ServiceError> {
    let ids = body.checked()?;
    let mut qb = states_query(visible_orgs(&state, &user).await?);
    qb.push(" AND i.id = ANY(").push_bind(ids).push(")");
    Ok(Json(fetch_states(&state.pool, qb).await?))
}

#[utoipa::path(get, path = "/chore/items/states", params(BboxQuery), responses((status = 200, body = HashMap<String, ItemState>)))]
async fn states_in_bbox(
    State(state): State<Arc<ChoreState>>,
    user: AuthUserExtractor,
    Query(query): Query<BboxQuery>,
) -> Result<Json<HashMap<String, ItemState>>, ServiceError> {
    let bbox = query.parse()?;
    let mut qb = states_query(visible_orgs(&state, &user).await?);
    qb.push(" AND i.latitude BETWEEN ")
        .push_bind(bbox.sw_lat())
        .push(" AND ")
        .push_bind(bbox.ne_lat())
        .push(" AND i.longitude BETWEEN ")
        .push_bind(bbox.sw_lng())
        .push(" AND ")
        .push_bind(bbox.ne_lng());
    Ok(Json(fetch_states(&state.pool, qb).await?))
}

fn routes() -> OpenApiRouter<Arc<ChoreState>> {
    OpenApiRouter::new()
        .routes(routes!(create_crew))
        .routes(routes!(assign_items))
        .routes(routes!(transfer_crew))
        .routes(routes!(set_state))
        .routes(routes!(states_by_ids, states_in_bbox))
}
