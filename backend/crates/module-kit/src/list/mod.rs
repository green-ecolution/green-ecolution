//! Shared machinery for paginated list queries.
//!
//! One `ListSpec` describes a list; `fetch` turns it into up to three
//! statements: the count within the caller's scope, the count after the
//! caller's own filters, and the page itself. Predicates and sort columns are
//! written once and reused across all three, which is the duplication this
//! module exists to remove.
//!
//! **Invariant.** Query text is authored in this repository and never derived
//! from request input; where a fragment must carry a configured constant it is
//! composed once at startup, never per request. Values always travel through
//! `push_bind`. These queries are assembled at runtime and are therefore not
//! covered by sqlx's compile-time checks; that split is what keeps them safe,
//! and the integration tests are what keep the column names honest.

pub mod contributed;
pub mod contributed_sort;
pub mod order;
pub mod predicate;
mod sql;

use domain::{
    RepositoryError,
    shared::pagination::{Page, Pagination, SearchPage},
};
use sqlx::{PgPool, Postgres, QueryBuilder, postgres::PgRow};

pub use contributed::AppliedFilters;
pub use contributed_sort::{AppliedSort, ListSort};
pub use order::SortColumns;
pub use predicate::{ArchiveFilter, Predicate};

use order::push_order_by;

pub struct ListSpec<'a> {
    base: &'a str,
    primary_key: &'a str,
    filter_joins: Vec<&'a str>,
    projection_joins: Vec<&'a str>,
    group_by: Option<&'a str>,
    scope: Vec<Predicate>,
    filters: Vec<Predicate>,
    sort: Option<(&'a str, bool, SortColumns)>,
    sort_by_value: Option<(&'a str, String, &'a str, bool)>,
    contributed_sort: Option<ContributedOrder<'a>>,
    tiebreak: Option<&'a str>,
    pagination: Pagination,
}

struct ContributedOrder<'a> {
    id_expr: &'a str,
    org_expr: &'a str,
    applied: AppliedSort,
    descending: bool,
}

impl<'a> ListSpec<'a> {
    /// `base` is the `FROM` clause including its alias, `primary_key` the
    /// aliased primary key used for counting and as the sort tiebreaker.
    pub fn new(base: &'a str, primary_key: &'a str) -> Self {
        Self {
            base,
            primary_key,
            filter_joins: Vec::new(),
            projection_joins: Vec::new(),
            group_by: None,
            scope: Vec::new(),
            filters: Vec::new(),
            sort: None,
            sort_by_value: None,
            contributed_sort: None,
            tiebreak: None,
            pagination: Pagination::default(),
        }
    }

    /// A join a filter depends on. Counts include it, and
    /// they switch to `COUNT(DISTINCT pk)` because such a join can multiply
    /// rows. A join that can multiply rows must be paired with a `group_by` on
    /// the primary key, or the page will return more rows than `total`
    /// reports — the builder cannot add `DISTINCT` itself without breaking
    /// aggregate projections.
    pub fn join(mut self, join: &'a str) -> Self {
        self.filter_joins.push(join);
        self
    }

    /// A join only the projection or the sort needs, typically to aggregate
    /// children or to order by a parent's column. The counts leave it out so
    /// they count records and not join rows, and stay a plain `COUNT(*)`.
    pub fn projection_join(mut self, join: &'a str) -> Self {
        self.projection_joins.push(join);
        self
    }

    pub fn group_by(mut self, group_by: &'a str) -> Self {
        self.group_by = Some(group_by);
        self
    }

    /// A restriction that is not the caller's own filter: visibility, provider,
    /// owning organization. It applies to `total_unfiltered` as well.
    pub fn scope(mut self, predicate: Option<Predicate>) -> Self {
        self.scope.extend(predicate);
        self
    }

    pub fn filter(mut self, predicate: Option<Predicate>) -> Self {
        self.filters.extend(predicate);
        self
    }

    /// Filters other modules contributed, applied like the caller's own: they
    /// narrow the page and `total`, not `total_unfiltered`. `id_expr` and
    /// `org_expr` are the aliased object id and owning organization.
    pub fn contributed(
        mut self,
        id_expr: &'a str,
        org_expr: &'a str,
        applied: AppliedFilters,
    ) -> Self {
        self.filters.extend(
            applied
                .0
                .into_iter()
                .map(|filter| filter.into_predicate(id_expr.to_owned(), org_expr.to_owned())),
        );
        self
    }

    pub fn sort(mut self, key: &'a str, descending: bool, columns: SortColumns) -> Self {
        self.sort = Some((key, descending, columns));
        self
    }

    /// Orders by `before <value> after`, with `value` bound rather than
    /// spliced in, for a sort that depends on caller input such as a key.
    /// Takes precedence over `sort`.
    pub fn sort_by_value(
        mut self,
        before: &'a str,
        value: String,
        after: &'a str,
        descending: bool,
    ) -> Self {
        self.sort_by_value = Some((before, value, after, descending));
        self
    }

    /// Orders by a sort another module contributed, objects without a key
    /// last; takes precedence over `sort` and `sort_by_value`. The join
    /// reaches only the page query: it yields at most one row per object, so
    /// the counts stay as they are. `id_expr` and `org_expr` are the aliased
    /// object id and owning organization. The join adds the columns
    /// `contributed_sort.id` and `sort_key`, so project explicitly, not `*`.
    pub fn contributed_sort(
        mut self,
        id_expr: &'a str,
        org_expr: &'a str,
        applied: AppliedSort,
        descending: bool,
    ) -> Self {
        self.contributed_sort = Some(ContributedOrder {
            id_expr,
            org_expr,
            applied,
            descending,
        });
        self
    }

    /// Extra ordering appended after the sort column and before the primary
    /// key, always ascending. Use it where a list has a natural secondary
    /// order a reader expects among ties — a name, say — that is not the
    /// primary key. Without it, ties on the sort column fall back straight to
    /// the primary key's own order, which for a UUIDv7 key is creation order
    /// — rarely what a reader expects among, say, several rows tied at the
    /// same status.
    pub fn tiebreak(mut self, expr: &'a str) -> Self {
        self.tiebreak = Some(expr);
        self
    }

    pub fn page(mut self, pagination: Pagination) -> Self {
        self.pagination = pagination;
        self
    }

    fn has_filters(&self) -> bool {
        !self.filters.is_empty()
    }

    fn push_where(&self, qb: &mut QueryBuilder<'a, Postgres>, with_filters: bool) {
        let predicates = self
            .scope
            .iter()
            .chain(
                self.filters
                    .iter()
                    .take(if with_filters { self.filters.len() } else { 0 }),
            );

        let mut first = true;
        for predicate in predicates {
            qb.push(if first { " WHERE " } else { " AND " });
            predicate.push(qb);
            first = false;
        }
    }

    fn count_builder(&self, with_filters: bool) -> QueryBuilder<'a, Postgres> {
        let mut qb: QueryBuilder<'a, Postgres> = QueryBuilder::new("SELECT ");
        if self.filter_joins.is_empty() {
            qb.push("COUNT(*)");
        } else {
            qb.push("COUNT(DISTINCT ").push(self.primary_key).push(")");
        }
        qb.push(" FROM ").push(self.base);
        for join in &self.filter_joins {
            qb.push(" ").push(*join);
        }
        self.push_where(&mut qb, with_filters);
        qb
    }

    fn page_builder(&self, columns: &str) -> QueryBuilder<'a, Postgres> {
        let mut qb: QueryBuilder<'a, Postgres> = QueryBuilder::new("SELECT ");
        qb.push(columns.to_owned()).push(" FROM ").push(self.base);
        for join in self.filter_joins.iter().chain(self.projection_joins.iter()) {
            qb.push(" ").push(*join);
        }
        if let Some(order) = &self.contributed_sort {
            order
                .applied
                .push_join(&mut qb, order.id_expr, order.org_expr);
        }
        self.push_where(&mut qb, true);
        if let Some(group_by) = self.group_by {
            qb.push(" GROUP BY ").push(group_by);
            // Postgres wants an ordered column grouped; one key per object
            // keeps the groups as they are.
            if self.contributed_sort.is_some() {
                qb.push(", ").push(AppliedSort::key_expr());
            }
        }
        if let Some(order) = &self.contributed_sort {
            qb.push(" ORDER BY ")
                .push(AppliedSort::key_expr())
                .push(if order.descending { " DESC" } else { " ASC" })
                .push(" NULLS LAST, ");
            if let Some(tiebreak) = self.tiebreak {
                qb.push(tiebreak).push(" ASC, ");
            }
            qb.push(self.primary_key).push(" ASC");
        } else if let Some((before, value, after, descending)) = &self.sort_by_value {
            qb.push(" ORDER BY ")
                .push(*before)
                .push_bind(value.clone())
                .push(*after)
                .push(if *descending { " DESC" } else { " ASC" })
                .push(" NULLS LAST, ");
            if let Some(tiebreak) = self.tiebreak {
                qb.push(tiebreak).push(" ASC, ");
            }
            qb.push(self.primary_key).push(" ASC");
        } else if let Some((key, descending, columns)) = self.sort {
            push_order_by(
                &mut qb,
                key,
                descending,
                columns,
                self.tiebreak,
                self.primary_key,
            );
        } else {
            qb.push(" ORDER BY ");
            if let Some(tiebreak) = self.tiebreak {
                qb.push(tiebreak).push(" ASC, ");
            }
            qb.push(self.primary_key).push(" ASC");
        }
        qb.push(" LIMIT ")
            .push_bind(i64::try_from(self.pagination.limit()).unwrap_or(i64::MAX))
            .push(" OFFSET ")
            .push_bind(i64::try_from(self.pagination.offset()).unwrap_or(i64::MAX));
        qb
    }

    #[cfg(test)]
    fn count_sql(&self, with_filters: bool) -> String {
        self.count_builder(with_filters).into_sql()
    }

    #[cfg(test)]
    fn page_sql(&self, columns: &str) -> String {
        self.page_builder(columns).into_sql()
    }

    /// Runs the list. `columns` is the projection, written exactly as the row
    /// type's `FromRow` expects its fields to be named.
    #[tracing::instrument(level = "trace", skip_all, fields(list.base = self.base))]
    pub async fn fetch<T>(
        self,
        pool: &PgPool,
        columns: &str,
    ) -> Result<SearchPage<T>, RepositoryError>
    where
        T: for<'r> sqlx::FromRow<'r, PgRow> + Send + Unpin,
    {
        let total: i64 = self
            .count_builder(true)
            .build_query_scalar()
            .fetch_one(pool)
            .await?;

        // Without a filter the two counts ask the same question, so the second
        // statement is pure cost.
        let total_unfiltered: i64 = if self.has_filters() {
            self.count_builder(false)
                .build_query_scalar()
                .fetch_one(pool)
                .await?
        } else {
            total
        };

        let mut page_builder = self.page_builder(columns);
        tracing::trace!(sql = page_builder.sql(), "list page query");
        let items: Vec<T> = page_builder.build_query_as().fetch_all(pool).await?;

        Ok(SearchPage {
            page: Page {
                items,
                total: total as u64,
            },
            total_unfiltered: total_unfiltered as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::shared::pagination::Pagination;

    const COLUMNS: SortColumns = &[("model", &["v.model"])];

    fn spec() -> ListSpec<'static> {
        ListSpec::new("vehicles v", "v.id")
            .scope(Predicate::any_of(
                "v.organization_id",
                vec![uuid::Uuid::nil()],
            ))
            .filter(Predicate::text_search(&["v.model"], Some("MAN".into())))
            .sort("model", false, COLUMNS)
            .page(Pagination::new(2, 25))
    }

    #[test]
    fn the_page_query_carries_filters_order_and_the_window() {
        let sql = spec().page_sql("v.id, v.model");

        assert!(sql.starts_with("SELECT v.id, v.model FROM vehicles v"));
        assert!(sql.contains("WHERE "));
        assert_eq!(sql.matches(" AND ").count(), 1);
        assert!(sql.contains("ORDER BY v.model ASC NULLS LAST, v.id ASC"));
        assert!(sql.contains("LIMIT "));
        assert!(sql.contains("OFFSET "));
    }

    #[test]
    fn a_tiebreak_lands_ascending_before_the_primary_key() {
        let sql = spec().tiebreak("v.number_plate").page_sql("v.id, v.model");

        assert!(sql.contains("ORDER BY v.model ASC NULLS LAST, v.number_plate ASC, v.id ASC"));
    }

    #[test]
    fn without_a_tiebreak_the_order_by_is_unchanged() {
        // Pins that adding the `tiebreak` field didn't alter any spec that
        // never calls `.tiebreak(...)`.
        let sql = spec().page_sql("v.id, v.model");

        assert!(sql.contains("ORDER BY v.model ASC NULLS LAST, v.id ASC"));
    }

    #[test]
    fn a_sort_by_a_bound_value_keeps_the_value_out_of_the_sql() {
        let sql = ListSpec::new("vehicles v", "v.id")
            .sort_by_value("f(v.id, ", "x'); DROP TABLE v; --".to_string(), ")", true)
            .tiebreak("v.number_plate")
            .page(Pagination::default())
            .page_sql("v.id");

        assert!(
            sql.ends_with(
                "ORDER BY f(v.id, $1) DESC NULLS LAST, v.number_plate ASC, v.id ASC LIMIT $2 OFFSET $3"
            ),
            "{sql}"
        );
        assert!(!sql.contains("DROP"));
    }

    #[test]
    fn a_tiebreak_still_applies_when_no_sort_was_set() {
        let sql = ListSpec::new("regions r", "r.id")
            .tiebreak("r.name")
            .page(Pagination::default())
            .page_sql("r.id");

        assert!(sql.ends_with("ORDER BY r.name ASC, r.id ASC LIMIT $1 OFFSET $2"));
    }

    #[test]
    fn the_unfiltered_count_drops_the_filters_but_keeps_the_scope() {
        let sql = spec().count_sql(false);

        assert!(sql.contains("v.organization_id"));
        assert!(!sql.contains("ILIKE"));
        assert!(!sql.contains("ORDER BY"));
        assert!(!sql.contains("LIMIT"));
    }

    #[test]
    fn contributed_filters_reach_both_filtered_statements_but_not_the_unfiltered_count() {
        let applied = || {
            AppliedFilters(vec![contributed::AppliedFilter {
                orgs: vec![uuid::Uuid::nil()],
                subquery: contributed::ObjectSubquery::new(|qb| {
                    qb.push("SELECT s.item_id FROM chore_item_states s WHERE s.status = ANY(")
                        .push_bind(vec!["late".to_owned()])
                        .push(")");
                }),
            }])
        };
        let spec = || {
            ListSpec::new("stock_items x", "x.id")
                .scope(Predicate::any_of(
                    "x.organization_id",
                    vec![uuid::Uuid::nil()],
                ))
                .contributed("x.id", "x.organization_id", applied())
                .page(Pagination::default())
        };
        let guarded = "(x.organization_id = ANY($2) AND x.id IN (SELECT s.item_id FROM chore_item_states s WHERE s.status = ANY($3)))";

        assert!(spec().has_filters());
        assert!(
            spec().count_sql(true).contains(guarded),
            "{}",
            spec().count_sql(true)
        );
        assert!(
            spec().page_sql("x.id").contains(guarded),
            "{}",
            spec().page_sql("x.id")
        );
        let unfiltered = spec().count_sql(false);
        assert!(!unfiltered.contains("chore_item_states"), "{unfiltered}");
        assert!(
            unfiltered.contains("x.organization_id = ANY($1)"),
            "{unfiltered}"
        );
    }

    fn due_sort() -> AppliedSort {
        AppliedSort {
            orgs: vec![uuid::Uuid::nil()],
            subquery: contributed_sort::ObjectSortSubquery::new(|qb| {
                qb.push("SELECT s.item_id AS id, s.due_at AS sort_key FROM chore_item_states s WHERE s.status <> ")
                    .push_bind("x'); DROP TABLE x; --".to_owned());
            }),
        }
    }

    fn sorted_items() -> ListSpec<'static> {
        ListSpec::new("stock_items x", "x.id")
            .scope(Predicate::any_of(
                "x.organization_id",
                vec![uuid::Uuid::nil()],
            ))
            .sort("model", false, COLUMNS)
            .contributed_sort("x.id", "x.organization_id", due_sort(), true)
            .tiebreak("x.number")
            .page(Pagination::default())
    }

    #[test]
    fn a_contributed_sort_left_joins_its_subquery_and_orders_by_its_key_nulls_last() {
        let sql = sorted_items().page_sql("x.id");

        assert_eq!(
            sql,
            "SELECT x.id FROM stock_items x \
             LEFT JOIN (SELECT s.item_id AS id, s.due_at AS sort_key FROM chore_item_states s WHERE s.status <> $1) contributed_sort \
             ON contributed_sort.id = x.id AND x.organization_id = ANY($2) \
             WHERE x.organization_id = ANY($3) \
             ORDER BY contributed_sort.sort_key DESC NULLS LAST, x.number ASC, x.id ASC \
             LIMIT $4 OFFSET $5"
        );
        assert!(!sql.contains("DROP"));
    }

    #[test]
    fn a_contributed_sort_leaves_the_counts_alone() {
        let spec = sorted_items();

        assert!(!spec.has_filters());
        assert!(!spec.count_sql(true).contains("contributed_sort"));
    }

    #[test]
    fn a_grouped_list_groups_by_the_contributed_key_too() {
        let sql = ListSpec::new("thing_groups tc", "tc.id")
            .projection_join("LEFT JOIN things t ON t.group_id = tc.id")
            .group_by("tc.id")
            .contributed_sort("tc.id", "tc.organization_id", due_sort(), false)
            .page(Pagination::default())
            .page_sql("tc.id, count(t.id)");

        assert!(
            sql.contains(" GROUP BY tc.id, contributed_sort.sort_key ORDER BY contributed_sort.sort_key ASC NULLS LAST, tc.id ASC"),
            "{sql}"
        );
    }

    #[test]
    fn no_contributed_filter_adds_nothing() {
        let spec = ListSpec::new("stock_items x", "x.id")
            .contributed("x.id", "x.organization_id", AppliedFilters::default())
            .page(Pagination::default());

        assert!(!spec.has_filters());
    }

    #[test]
    fn counts_leave_out_projection_only_joins() {
        let sql = ListSpec::new("thing_groups tc", "tc.id")
            .projection_join("LEFT JOIN things t ON t.group_id = tc.id")
            .group_by("tc.id")
            .sort("model", false, COLUMNS)
            .page(Pagination::default())
            .count_sql(true);

        assert!(!sql.contains("LEFT JOIN things"));
        assert!(!sql.contains("GROUP BY"));
    }

    #[test]
    fn a_filtering_join_forces_a_distinct_count() {
        let sql = ListSpec::new("thing_groups tc", "tc.id")
            .join("LEFT JOIN things t ON t.group_id = tc.id")
            .sort("model", false, COLUMNS)
            .page(Pagination::default())
            .count_sql(true);

        assert!(sql.contains("COUNT(DISTINCT tc.id)"));
        assert!(sql.contains("LEFT JOIN things"));
    }

    #[test]
    fn without_a_filter_there_is_nothing_to_count_twice() {
        let spec = ListSpec::new("regions r", "r.id")
            .sort("model", false, COLUMNS)
            .page(Pagination::default());

        assert!(!spec.has_filters());
    }

    #[test]
    fn limit_and_offset_are_bound_not_formatted() {
        let sql = spec().page_sql("v.id, v.model");

        assert!(sql.contains("LIMIT $"), "limit must be bound: {sql}");
        assert!(sql.contains("OFFSET $"), "offset must be bound: {sql}");
    }

    #[test]
    fn no_sort_still_orders_by_the_primary_key() {
        let sql = ListSpec::new("regions r", "r.id")
            .page(Pagination::default())
            .page_sql("r.id");

        assert!(sql.ends_with("ORDER BY r.id ASC LIMIT $1 OFFSET $2"));
    }
}
