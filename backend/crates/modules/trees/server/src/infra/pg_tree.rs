use chrono::NaiveDateTime;
use domain::{IdSliceExt, RawId};
use serde_json::Value;
use sqlx::{PgPool, Postgres, QueryBuilder};

use domain::{
    Id, RepositoryError,
    authorization::Visibility,
    organization::Organization,
    shared::{
        coordinates::Coordinate,
        distance::Distance,
        pagination::{Page, Pagination, SearchPage},
    },
};
use module_kit::list::{AppliedFilters, ListSpec, Predicate, SortColumns};
use trees_domain::{
    planting_year::PlantingYear,
    tree::{
        Tree, TreeDraft, TreeMarker, TreeReader, TreeSearchPage, TreeSearchQuery, TreeSnapshot,
        TreeView, TreeViewWithDistance, TreeWriter,
    },
};

use crate::service::tree_service::{ContributedOrder, TreeSearch};

/// Organization scope of a tree query: the orgs the caller may see, narrowed
/// by the single org the caller asked for.
///
/// Folded into one id list on purpose. `sqlx::query!` only accepts a literal,
/// so a shared SQL fragment is impossible; keeping the scope out of the SQL
/// leaves every tree query with the same single `organization_id = ANY($n)`
/// predicate and this function as the only place the rule lives. Requesting an
/// invisible org yields an empty list, i.e. no rows rather than an error.
fn org_scope_ids(visible: Visibility, requested: Option<Id<Organization>>) -> Option<Vec<RawId>> {
    let requested = requested.map(|id| id.value());
    match (visible.into_raw_ids(), requested) {
        (None, None) => None,
        (None, Some(org)) => Some(vec![org]),
        (Some(visible), None) => Some(visible),
        (Some(visible), Some(org)) => Some(visible.into_iter().filter(|id| *id == org).collect()),
    }
}

pub struct PgTreeRepository {
    pool: PgPool,
}

impl PgTreeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Flat row shape shared by every `view_*` query on `trees`; the rename to
/// `TreeView` (`number` → `tree_number`) happens in the `From` impl.
#[derive(sqlx::FromRow)]
struct TreeViewRow {
    id: RawId,
    updated_at: NaiveDateTime,
    sensor_id: Option<String>,
    planting_year: i32,
    species: String,
    number: String,
    latitude: f64,
    longitude: f64,
    description: Option<String>,
    provider: Option<String>,
    additional_info: Option<Value>,
    organization_id: RawId,
}

impl From<TreeViewRow> for TreeView {
    fn from(row: TreeViewRow) -> Self {
        let created_at = Id::<Tree>::new(row.id)
            .created_at()
            .expect("trees.id is minted as uuid v7");
        Self {
            id: row.id,
            created_at,
            updated_at: row.updated_at.and_utc(),
            sensor_id: row.sensor_id,
            planting_year: row.planting_year as u32,
            species: row.species,
            tree_number: row.number,
            latitude: row.latitude,
            longitude: row.longitude,
            description: row.description,
            provider: row.provider,
            additional_info: row.additional_info,
            organization_id: row.organization_id,
        }
    }
}

/// `view_nearest` extends [`TreeViewRow`] with the distance from the query point.
struct TreeViewWithDistanceRow {
    id: RawId,
    updated_at: NaiveDateTime,
    sensor_id: Option<String>,
    planting_year: i32,
    species: String,
    number: String,
    latitude: f64,
    longitude: f64,
    description: Option<String>,
    provider: Option<String>,
    additional_info: Option<Value>,
    organization_id: RawId,
    distance: f64,
}

impl TryFrom<TreeViewWithDistanceRow> for TreeViewWithDistance {
    type Error = RepositoryError;

    fn try_from(row: TreeViewWithDistanceRow) -> Result<Self, Self::Error> {
        let distance = Distance::new(row.distance)?;
        let tree = TreeView::from(TreeViewRow {
            id: row.id,
            updated_at: row.updated_at,
            sensor_id: row.sensor_id,
            planting_year: row.planting_year,
            species: row.species,
            number: row.number,
            latitude: row.latitude,
            longitude: row.longitude,
            description: row.description,
            provider: row.provider,
            additional_info: row.additional_info,
            organization_id: row.organization_id,
        });
        Ok(Self { tree, distance })
    }
}

#[derive(sqlx::FromRow)]
struct TreeMarkerRow {
    id: RawId,
    latitude: f64,
    longitude: f64,
    number: String,
    has_sensor: bool,
    organization_id: RawId,
}

/// The sensor attached to tree `t`. `query!` only takes literals, so every
/// macro query spells this join out verbatim; keep them identical.
const TREE_SENSOR_JOIN: &str = "LEFT JOIN sensor_attachments sa \
    ON sa.module_key = 'trees' AND sa.target_kind = 'tree' AND sa.target_id = t.id";

const TREE_COLUMNS: &str = "t.id, t.updated_at, sa.sensor_id AS sensor_id, t.planting_year, \
    t.species, t.number, t.latitude, t.longitude, t.description, \
    t.provider, t.additional_informations AS additional_info, t.organization_id";

// Tree numbers are text and may carry a letter prefix (A1001, B2012), so a
// plain text sort puts 1005 before 9 and a ::bigint cast throws. Prefix first,
// then the digits numerically; ::numeric cannot overflow the way ::bigint
// would on an absurdly long number. `idx_trees_number_sort` indexes exactly
// these two expressions; change them together or the ascending sort falls
// back to sorting the whole table.
const TREE_SORT_COLUMNS: SortColumns = &[
    (
        "number",
        &[
            r"substring(t.number from '^\D*')",
            r"NULLIF(substring(t.number from '\d+'), '')::numeric",
        ],
    ),
    ("species", &["t.species"]),
    ("planting_year", &["t.planting_year"]),
];

fn planting_years(query: &TreeSearchQuery) -> Vec<i32> {
    query
        .planting_years
        .iter()
        .map(|py| py.year() as i32)
        .collect()
}

#[async_trait::async_trait]
impl TreeReader for PgTreeRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn by_id(&self, id: Id<Tree>) -> Result<Tree, RepositoryError> {
        let snap = sqlx::query_as!(
            TreeSnapshot,
            r#"SELECT id, planting_year, species, number AS tree_number,
                      latitude, longitude, description, provider,
                      additional_informations AS additional_info, organization_id
            FROM trees WHERE id = $1"#,
            id.value()
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(RepositoryError::NotFound)?;

        Ok(Tree::reconstitute(snap))
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<Tree>, RepositoryError> {
        let id_values: Vec<RawId> = ids.to_values();
        let snaps = sqlx::query_as!(
            TreeSnapshot,
            r#"SELECT id, planting_year, species, number AS tree_number,
                      latitude, longitude, description, provider,
                      additional_informations AS additional_info, organization_id
            FROM trees WHERE id = ANY($1::uuid[])"#,
            &id_values
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(snaps.into_iter().map(Tree::reconstitute).collect())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_by_id(&self, id: Id<Tree>) -> Result<TreeView, RepositoryError> {
        let row = sqlx::query_as!(
            TreeViewRow,
            r#"SELECT t.id, t.updated_at, sa.sensor_id AS "sensor_id?",
                      t.planting_year, t.species, t.number, t.latitude, t.longitude,
                      t.description, t.provider,
                      t.additional_informations AS additional_info, t.organization_id
            FROM trees t
            LEFT JOIN sensor_attachments sa
                   ON sa.module_key = 'trees' AND sa.target_kind = 'tree' AND sa.target_id = t.id
            WHERE t.id = $1"#,
            id.value()
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(RepositoryError::NotFound)?;

        Ok(row.into())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<TreeView>, RepositoryError> {
        let id_values: Vec<RawId> = ids.to_values();
        let rows = sqlx::query_as!(
            TreeViewRow,
            r#"SELECT t.id, t.updated_at, sa.sensor_id AS "sensor_id?",
                      t.planting_year, t.species, t.number, t.latitude, t.longitude,
                      t.description, t.provider,
                      t.additional_informations AS additional_info, t.organization_id
            FROM trees t
            LEFT JOIN sensor_attachments sa
                   ON sa.module_key = 'trees' AND sa.target_kind = 'tree' AND sa.target_id = t.id
            WHERE t.id = ANY($1::uuid[])"#,
            &id_values
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn view_search(
        &self,
        query: TreeSearchQuery,
        pagination: Pagination,
    ) -> Result<TreeSearchPage, RepositoryError> {
        TreeSearch::view_search(self, query, AppliedFilters::default(), None, pagination).await
    }

    async fn view_markers(
        &self,
        query: TreeSearchQuery,
    ) -> Result<Vec<TreeMarker>, RepositoryError> {
        TreeSearch::view_markers(self, query, AppliedFilters::default()).await
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_nearest(
        &self,
        coord: Coordinate,
        radius: Distance,
        limit: u32,
        visible: Visibility,
    ) -> Result<Vec<TreeViewWithDistance>, RepositoryError> {
        let visible_ids = visible.into_raw_ids();
        let rows = sqlx::query_as!(
            TreeViewWithDistanceRow,
            r#"WITH distances AS (
                SELECT *,
                    ST_Distance(
                        geometry::geography,
                        ST_SetSRID(ST_MakePoint($2, $1), 4326)::geography
                    )::float8 AS dist
                FROM trees
                WHERE ST_DWithin(
                    geometry::geography,
                    ST_SetSRID(ST_MakePoint($2, $1), 4326)::geography,
                    $3
                )
                AND ($5::uuid[] IS NULL OR organization_id = ANY($5))
            )
            SELECT t.id, t.updated_at, sa.sensor_id AS "sensor_id?",
                      t.planting_year, t.species, t.number, t.latitude, t.longitude,
                      t.description, t.provider,
                      t.additional_informations AS additional_info, t.organization_id,
                      t.dist AS "distance!: f64"
            FROM distances t
            LEFT JOIN sensor_attachments sa
                   ON sa.module_key = 'trees' AND sa.target_kind = 'tree' AND sa.target_id = t.id
            ORDER BY t.dist ASC
            LIMIT $4"#,
            coord.latitude(),
            coord.longitude(),
            radius.meters(),
            limit as i64,
            visible_ids.as_deref(),
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn find_nearest(
        &self,
        coord: Coordinate,
        radius: Distance,
    ) -> Result<Option<Tree>, RepositoryError> {
        let snap = sqlx::query_as!(
            TreeSnapshot,
            r#"SELECT id, planting_year, species, number AS tree_number,
                      latitude, longitude, description, provider,
                      additional_informations AS additional_info, organization_id
            FROM trees
            WHERE ST_DWithin(
                geometry::geography,
                ST_SetSRID(ST_MakePoint($2, $1), 4326)::geography,
                $3
            )
            ORDER BY ST_Distance(
                geometry::geography,
                ST_SetSRID(ST_MakePoint($2, $1), 4326)::geography
            ) ASC
            LIMIT 1"#,
            coord.latitude(),
            coord.longitude(),
            radius.meters(),
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(snap.map(Tree::reconstitute))
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn distinct_planting_years(
        &self,
        visible: Visibility,
    ) -> Result<Vec<PlantingYear>, RepositoryError> {
        let visible_ids = visible.into_raw_ids();
        let rows = sqlx::query_scalar!(
            r#"SELECT DISTINCT planting_year FROM trees
            WHERE ($1::uuid[] IS NULL OR organization_id = ANY($1))
            ORDER BY planting_year ASC"#,
            visible_ids.as_deref(),
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|y| PlantingYear::reconstitute(y as u32))
            .collect())
    }
}

#[async_trait::async_trait]
impl TreeSearch for PgTreeRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_search(
        &self,
        query: TreeSearchQuery,
        filters: AppliedFilters,
        order: Option<ContributedOrder>,
        pagination: Pagination,
    ) -> Result<TreeSearchPage, RepositoryError> {
        let planting_years = planting_years(&query);
        let ids: Vec<RawId> = query.ids.to_values();
        let mut spec = ListSpec::new("trees t", "t.id")
            .join(TREE_SENSOR_JOIN)
            .scope(Predicate::equals(
                "t.provider",
                query.provider.as_ref().map(|p| p.as_str().to_owned()),
            ))
            .scope(Predicate::any_of_opt(
                "t.organization_id",
                org_scope_ids(query.visible, query.organization_id),
            ))
            .filter(Predicate::text_search(&["t.number", "t.species"], query.q))
            .filter(Predicate::any_of("t.planting_year", planting_years))
            .filter(Predicate::any_of("t.id", ids))
            .filter(Predicate::is_present("sa.sensor_id", query.has_sensor))
            .contributed("t.id", "t.organization_id", filters)
            .sort(
                query.sort.field.as_sql_key(),
                query.sort.direction.is_descending(),
                TREE_SORT_COLUMNS,
            );
        if let Some(order) = order {
            spec = spec.contributed_sort("t.id", "t.organization_id", order.sort, order.descending);
        }
        let page = spec
            .page(pagination)
            .fetch::<TreeViewRow>(&self.pool, TREE_COLUMNS)
            .await?;

        Ok(SearchPage {
            page: Page {
                items: page.page.items.into_iter().map(Into::into).collect(),
                total: page.page.total,
            },
            total_unfiltered: page.total_unfiltered,
        })
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn view_markers(
        &self,
        query: TreeSearchQuery,
        filters: AppliedFilters,
    ) -> Result<Vec<TreeMarker>, RepositoryError> {
        let planting_years = planting_years(&query);
        let provider = query.provider.as_ref().map(|p| p.as_str().to_owned());
        let scope_ids = org_scope_ids(query.visible, query.organization_id);

        let mut qb: QueryBuilder<'_, Postgres> = QueryBuilder::new(
            "SELECT t.id, t.latitude, t.longitude, t.number, t.organization_id, \
             (sa.sensor_id IS NOT NULL) AS has_sensor FROM trees t ",
        );
        qb.push(TREE_SENSOR_JOIN);
        qb.push(" WHERE TRUE");
        if !planting_years.is_empty() {
            qb.push(" AND t.planting_year = ANY(")
                .push_bind(planting_years)
                .push(")");
        }
        if let Some(provider) = provider {
            qb.push(" AND t.provider = ").push_bind(provider);
        }
        if let Some(bbox) = query.bbox {
            qb.push(" AND ST_Intersects(t.geometry, ST_MakeEnvelope(")
                .push_bind(bbox.sw_lng())
                .push(", ")
                .push_bind(bbox.sw_lat())
                .push(", ")
                .push_bind(bbox.ne_lng())
                .push(", ")
                .push_bind(bbox.ne_lat())
                .push(", 4326))");
        }
        if let Some(orgs) = scope_ids {
            qb.push(" AND t.organization_id = ANY(")
                .push_bind(orgs)
                .push(")");
        }
        filters.push_where(&mut qb, "t.id", "t.organization_id");
        qb.push(" ORDER BY t.id");

        let rows: Vec<TreeMarkerRow> = qb.build_query_as().fetch_all(&self.pool).await?;
        Ok(rows
            .into_iter()
            .map(|row| TreeMarker {
                id: row.id,
                latitude: row.latitude,
                longitude: row.longitude,
                tree_number: row.number,
                has_sensor: row.has_sensor,
                organization_id: row.organization_id,
            })
            .collect())
    }
}

#[async_trait::async_trait]
impl TreeWriter for PgTreeRepository {
    #[tracing::instrument(level = "trace", skip_all)]
    async fn save_new(&self, draft: TreeDraft) -> Result<Tree, RepositoryError> {
        let lat = draft.coordinate.latitude();
        let lng = draft.coordinate.longitude();
        let id = Id::<Tree>::new_v7();

        sqlx::query!(
            r#"INSERT INTO trees (id, planting_year, species, number, description,
                                  latitude, longitude, geometry, provider,
                                  additional_informations, organization_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7,
                    ST_SetSRID(ST_MakePoint($7, $6), 4326), $8, $9, $10)"#,
            id.value(),
            draft.planting_year.year() as i32,
            draft.species.as_str(),
            draft.tree_number.as_str(),
            draft.description.as_deref(),
            lat,
            lng,
            draft.provenance.provider().map(|p| p.as_str().to_string()),
            draft.provenance.additional_info().cloned(),
            draft.organization_id.value(),
        )
        .execute(&self.pool)
        .await?;

        self.by_id(id).await
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn save(&self, tree: &Tree) -> Result<(), RepositoryError> {
        let lat = tree.coordinate.latitude();
        let lng = tree.coordinate.longitude();

        let result = sqlx::query!(
            r#"UPDATE trees SET
                planting_year = $2,
                species = $3,
                number = $4,
                description = $5,
                latitude = $6,
                longitude = $7,
                geometry = ST_SetSRID(ST_MakePoint($7, $6), 4326),
                provider = $8,
                additional_informations = $9,
                organization_id = $10
            WHERE id = $1"#,
            tree.id.value(),
            tree.planting_year.year() as i32,
            tree.species.as_str(),
            tree.tree_number.as_str(),
            tree.description.as_deref(),
            lat,
            lng,
            tree.provenance().provider().map(|p| p.as_str().to_string()),
            tree.provenance().additional_info().cloned(),
            tree.organization_id().value(),
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip_all)]
    async fn delete(&self, id: Id<Tree>) -> Result<(), RepositoryError> {
        let result = sqlx::query!("DELETE FROM trees WHERE id = $1", id.value())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn org(n: u128) -> Id<Organization> {
        Id::new(uuid::Uuid::from_u128(n))
    }

    fn only(ids: &[u128]) -> Visibility {
        Visibility::Only(ids.iter().map(|n| org(*n)).collect::<BTreeSet<_>>())
    }

    #[test]
    fn unrestricted_without_request_does_not_filter() {
        assert_eq!(org_scope_ids(Visibility::Unrestricted, None), None);
    }

    #[test]
    fn unrestricted_with_request_filters_to_that_org() {
        let ids = org_scope_ids(Visibility::Unrestricted, Some(org(7)));
        assert_eq!(ids, Some(vec![org(7).value()]));
    }

    #[test]
    fn request_narrows_the_visible_orgs() {
        let ids = org_scope_ids(only(&[1, 2]), Some(org(2))).unwrap();
        assert_eq!(ids, vec![org(2).value()]);
    }

    #[test]
    fn requesting_an_invisible_org_matches_nothing() {
        let ids = org_scope_ids(only(&[1, 2]), Some(org(9))).unwrap();
        assert!(ids.is_empty());
    }
}
