//! List filters a task module registers on the objects of the inventory it
//! builds on. The inventory applies them in its own list and marker queries,
//! so pagination and counts stay right; on the wire each one is the query
//! parameter `<task key>.<name>`, repeatable.

use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

use async_trait::async_trait;
use axum::{extract::FromRequestParts, http::request::Parts};
use domain::{
    Id, RepositoryError,
    authorization::{Caller, Permission, Visibility},
    module::{ModuleActivationReader, ModuleKey},
    organization::Organization,
};
use sqlx::{Postgres, QueryBuilder};
use uuid::Uuid;

use super::Predicate;
use crate::{
    error::ServiceError, http::extractors::query::QueryParamRejection, lifecycle::ObjectKindRef,
    ports::Authorizer,
};

pub(super) type PushFn = Box<dyn Fn(&mut QueryBuilder<'_, Postgres>) + Send + Sync>;

/// A `SELECT <object id> …` the kit places inside `<id> IN (…)`.
///
/// Same invariant as [`super::Predicate`]: the text the closure pushes is
/// written in this repository, never taken from a request; every value,
/// including the filter's own parameter values, goes through `push_bind`.
pub struct ObjectSubquery {
    push: PushFn,
}

impl ObjectSubquery {
    pub fn new(push: impl Fn(&mut QueryBuilder<'_, Postgres>) + Send + Sync + 'static) -> Self {
        Self {
            push: Box::new(push),
        }
    }

    fn push(&self, qb: &mut QueryBuilder<'_, Postgres>) {
        (self.push)(qb)
    }
}

#[async_trait]
pub trait ObjectFilter: Send + Sync {
    /// The part after the dot in `<task key>.<name>`.
    fn name(&self) -> &'static str;

    /// `orgs` are the organizations the filter may judge objects in; a filter
    /// with per-organization rules reads them for these only. Bad `values`
    /// answer 400 `request.validation_failed`.
    async fn subquery(
        &self,
        values: &[String],
        orgs: &[Id<Organization>],
    ) -> Result<ObjectSubquery, ServiceError>;
}

#[derive(Clone)]
pub struct RegisteredFilter {
    pub object: ObjectKindRef,
    /// The module that registered the filter, not the object's.
    pub module: ModuleKey,
    pub filter: Arc<dyn ObjectFilter>,
}

#[derive(Debug, thiserror::Error)]
#[error("the object filters are already installed")]
pub struct FiltersAlreadyInstalled;

/// Filled once after every module is built: an inventory gets its filter
/// handle before the tasks built on it register their filters.
#[derive(Clone, Default)]
pub struct FilterRegistry(Arc<OnceLock<Vec<RegisteredFilter>>>);

impl FilterRegistry {
    pub fn installed(filters: Vec<RegisteredFilter>) -> Self {
        let registry = Self::default();
        let _ = registry.0.set(filters);
        registry
    }

    pub fn install(&self, filters: Vec<RegisteredFilter>) -> Result<(), FiltersAlreadyInstalled> {
        self.0.set(filters).map_err(|_| FiltersAlreadyInstalled)
    }
}

/// Every `<module>.<name>` query parameter with a valid module key, values in
/// request order. Other parameters are left to the handler's own `Query<…>`,
/// which therefore must not use `deny_unknown_fields`.
///
/// The keys depend on the registered tasks, so they are absent from the
/// OpenAPI spec and clients send them untyped, repeated without brackets
/// (`chore.status=a&chore.status=b`, not `chore.status[]=a`). An inventory
/// must not name a parameter of its own with a dot: it would be claimed here
/// and answer 400 `filter.unknown`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContributedFilterParams(pub BTreeMap<(ModuleKey, String), Vec<String>>);

impl ContributedFilterParams {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ContributedFilterParams {
    type Rejection = QueryParamRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let axum_extra::extract::Query(pairs) =
            axum_extra::extract::Query::<Vec<(String, String)>>::from_request_parts(parts, state)
                .await?;
        let mut params: BTreeMap<(ModuleKey, String), Vec<String>> = BTreeMap::new();
        for (key, value) in pairs {
            let Some((module, name)) = key.split_once('.') else {
                continue;
            };
            let Ok(module) = ModuleKey::new(module) else {
                continue;
            };
            if name.is_empty() {
                continue;
            }
            params
                .entry((module, name.to_owned()))
                .or_default()
                .push(value);
        }
        Ok(Self(params))
    }
}

pub(crate) struct AppliedFilter {
    pub(crate) orgs: Vec<Uuid>,
    pub(crate) subquery: ObjectSubquery,
}

impl AppliedFilter {
    /// `(<org> = ANY($orgs) AND <id> IN (<subquery>))`
    pub(crate) fn push_guarded(
        &self,
        qb: &mut QueryBuilder<'_, Postgres>,
        id_expr: &str,
        org_expr: &str,
    ) {
        qb.push("(")
            .push(org_expr)
            .push(" = ANY(")
            .push_bind(self.orgs.clone())
            .push(") AND ")
            .push(id_expr)
            .push(" IN (");
        self.subquery.push(qb);
        qb.push("))");
    }

    pub(super) fn into_predicate(self, id_expr: String, org_expr: String) -> Predicate {
        Predicate::new(move |qb| self.push_guarded(qb, &id_expr, &org_expr))
    }
}

/// The filters of one request, each limited to the organizations where its
/// module is active and the caller may read the objects.
#[derive(Default)]
pub struct AppliedFilters(pub(crate) Vec<AppliedFilter>);

impl AppliedFilters {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Writes ` AND (…)` per filter, for a hand-written query that already
    /// has a `WHERE`. `id_expr` and `org_expr` are static text of the
    /// inventory's query, e.g. `x.id` and `x.organization_id`.
    pub fn push_where(&self, qb: &mut QueryBuilder<'_, Postgres>, id_expr: &str, org_expr: &str) {
        for filter in &self.0 {
            qb.push(" AND ");
            filter.push_guarded(qb, id_expr, org_expr);
        }
    }
}

/// The filters registered on one object kind of the inventory holding it.
#[derive(Clone)]
pub struct ObjectFilters {
    object: ObjectKindRef,
    authorization: Arc<dyn Authorizer>,
    activation: Arc<dyn ModuleActivationReader>,
    registry: FilterRegistry,
}

impl ObjectFilters {
    pub fn new(
        object: ObjectKindRef,
        authorization: Arc<dyn Authorizer>,
        activation: Arc<dyn ModuleActivationReader>,
        registry: FilterRegistry,
    ) -> Self {
        Self {
            object,
            authorization,
            activation,
            registry,
        }
    }

    /// `read` is the inventory resource's read permission. An unknown filter
    /// answers 400 `filter.unknown`, one whose module is active in no
    /// organization the caller may read in 400 `filter.inactive`.
    pub async fn resolve(
        &self,
        caller: Caller,
        read: Permission,
        params: &ContributedFilterParams,
    ) -> Result<AppliedFilters, ServiceError> {
        if params.is_empty() {
            return Ok(AppliedFilters::default());
        }
        let installed = self.registry.0.get().ok_or_else(|| {
            RepositoryError::Internal("object filters used before startup installed them".into())
        })?;
        let chosen = params
            .0
            .iter()
            .map(|((module, name), values)| {
                installed
                    .iter()
                    .find(|f| {
                        f.object == self.object && &f.module == module && f.filter.name() == name
                    })
                    .map(|f| (f, values))
                    .ok_or_else(|| ServiceError::UnknownFilter {
                        param: format!("{module}.{name}"),
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;

        let visible = self.authorization.visible_orgs_for(caller, read).await?;
        let mut applied = Vec::with_capacity(chosen.len());
        for (registered, values) in chosen {
            let orgs = active_where_visible(&visible, self.activation.as_ref(), &registered.module)
                .await?;
            if orgs.is_empty() {
                return Err(ServiceError::FilterInactive {
                    module: registered.module.to_string(),
                });
            }
            let subquery = registered.filter.subquery(values, &orgs).await?;
            applied.push(AppliedFilter {
                orgs: orgs.iter().map(Id::value).collect(),
                subquery,
            });
        }
        Ok(AppliedFilters(applied))
    }
}

/// The organizations where `module` is active and the caller may read the
/// objects: the only ones a contribution of `module` may judge objects in.
pub(crate) async fn active_where_visible(
    visible: &Visibility,
    activation: &dyn ModuleActivationReader,
    module: &ModuleKey,
) -> Result<Vec<Id<Organization>>, ServiceError> {
    let active = activation.active_orgs(module).await?;
    Ok(match visible {
        Visibility::Unrestricted => active.into_iter().collect(),
        Visibility::Only(ids) => ids.intersection(&active).copied().collect(),
    })
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, sync::Mutex};

    use axum::{Router, body::Body, http::Request, routing::get};
    use domain::{
        authorization::{AccessContext, Action, EffectivePermissions, OrgHierarchy, ResourceKey},
        target::TargetKind,
    };
    use tower::ServiceExt;

    use super::*;
    use crate::fakes::{FakeActivation, FakeAuthorizer};

    const ITEM: ResourceKey = ResourceKey::declare("stock_item");

    fn key(name: &str) -> ModuleKey {
        ModuleKey::new(name).unwrap()
    }

    fn items() -> ObjectKindRef {
        ObjectKindRef {
            module: key("stock"),
            kind: TargetKind::new("item").unwrap(),
        }
    }

    fn read() -> Permission {
        Permission::new(ITEM, Action::Read)
    }

    fn caller() -> Caller {
        Caller {
            user_id: Uuid::now_v7(),
            scope: None,
        }
    }

    /// Writes the chore status subquery and records the organizations it was
    /// asked for.
    #[derive(Default)]
    struct Status {
        asked: Mutex<Vec<Vec<Id<Organization>>>>,
    }

    #[async_trait]
    impl ObjectFilter for Status {
        fn name(&self) -> &'static str {
            "status"
        }

        async fn subquery(
            &self,
            values: &[String],
            orgs: &[Id<Organization>],
        ) -> Result<ObjectSubquery, ServiceError> {
            self.asked.lock().unwrap().push(orgs.to_vec());
            let values = values.to_vec();
            Ok(ObjectSubquery::new(move |qb| {
                qb.push("SELECT s.item_id FROM chore_item_states s WHERE s.status = ANY(")
                    .push_bind(values.clone())
                    .push(")");
            }))
        }
    }

    fn registry(status: Arc<Status>) -> FilterRegistry {
        FilterRegistry::installed(vec![RegisteredFilter {
            object: items(),
            module: key("chore"),
            filter: status,
        }])
    }

    /// Read on items in exactly `orgs`.
    fn readable_in(orgs: &[Id<Organization>]) -> FakeAuthorizer {
        let read: BTreeSet<Permission> = [read()].into();
        FakeAuthorizer::with(AccessContext {
            permissions: EffectivePermissions::from_grants(
                orgs.iter().map(|org| (*org, read.clone())).collect(),
            ),
            hierarchy: OrgHierarchy::from_pairs(orgs.iter().map(|org| (*org, None))),
            scope: None,
        })
    }

    fn filters(
        authorizer: FakeAuthorizer,
        activation: FakeActivation,
        status: Arc<Status>,
    ) -> ObjectFilters {
        ObjectFilters::new(
            items(),
            Arc::new(authorizer),
            Arc::new(activation),
            registry(status),
        )
    }

    fn params(entries: &[(&str, &str, &[&str])]) -> ContributedFilterParams {
        ContributedFilterParams(
            entries
                .iter()
                .map(|(module, name, values)| {
                    (
                        (key(module), (*name).to_owned()),
                        values.iter().map(|v| (*v).to_owned()).collect(),
                    )
                })
                .collect(),
        )
    }

    async fn extracted(uri: &str) -> String {
        async fn handler(params: ContributedFilterParams) -> String {
            format!("{:?}", params.0)
        }
        let response = Router::new()
            .route("/", get(handler))
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn params_take_only_dotted_module_keys() {
        let body = extracted("/?q=x&chore.status=a&chore.status=b&Bad.x=1&chore.=c&.x=d").await;

        let expected = params(&[("chore", "status", &["a", "b"])]);
        assert_eq!(body, format!("{:?}", expected.0));
    }

    #[tokio::test]
    async fn no_query_is_no_filter() {
        let body = extracted("/").await;

        assert_eq!(body, "{}");
    }

    #[tokio::test]
    async fn an_unknown_name_is_filter_unknown() {
        let a = Id::new_v7();
        let filters = filters(
            readable_in(&[a]),
            FakeActivation::default().active_in(key("chore"), [a]),
            Arc::default(),
        );

        for (module, name) in [("chore", "colour"), ("other", "status")] {
            let err = filters
                .resolve(caller(), read(), &params(&[(module, name, &["x"])]))
                .await
                .err()
                .unwrap();

            assert!(
                matches!(err, ServiceError::UnknownFilter { ref param } if param == &format!("{module}.{name}")),
                "{err}"
            );
        }
    }

    #[tokio::test]
    async fn a_filter_on_another_object_kind_is_unknown() {
        let a = Id::new_v7();
        let filters = ObjectFilters::new(
            ObjectKindRef {
                module: key("stock"),
                kind: TargetKind::new("shelf").unwrap(),
            },
            Arc::new(readable_in(&[a])),
            Arc::new(FakeActivation::default().active_in(key("chore"), [a])),
            registry(Arc::default()),
        );

        let err = filters
            .resolve(caller(), read(), &params(&[("chore", "status", &["ok"])]))
            .await
            .err()
            .unwrap();

        assert!(matches!(err, ServiceError::UnknownFilter { .. }), "{err}");
    }

    #[tokio::test]
    async fn a_task_active_nowhere_visible_is_filter_inactive() {
        let (a, b) = (Id::new_v7(), Id::new_v7());
        let filters = filters(
            readable_in(&[a]),
            FakeActivation::default().active_in(key("chore"), [b]),
            Arc::default(),
        );

        let err = filters
            .resolve(caller(), read(), &params(&[("chore", "status", &["ok"])]))
            .await
            .err()
            .unwrap();

        assert!(
            matches!(err, ServiceError::FilterInactive { ref module } if module == "chore"),
            "{err}"
        );
    }

    #[tokio::test]
    async fn orgs_are_visible_and_active_intersected() {
        let (a, b, c) = (Id::new_v7(), Id::new_v7(), Id::new_v7());
        let activation = || FakeActivation::default().active_in(key("chore"), [b, c]);
        let status = Arc::new(Status::default());

        let restricted = filters(readable_in(&[a, b]), activation(), status.clone())
            .resolve(caller(), read(), &params(&[("chore", "status", &["ok"])]))
            .await
            .unwrap();
        let bypass = filters(FakeAuthorizer::unrestricted(), activation(), status.clone())
            .resolve(caller(), read(), &params(&[("chore", "status", &["ok"])]))
            .await
            .unwrap();

        assert_eq!(restricted.0[0].orgs, vec![b.value()]);
        let mut expected = vec![b.value(), c.value()];
        expected.sort();
        assert_eq!(bypass.0[0].orgs, expected);
        let mut active = vec![b, c];
        active.sort();
        assert_eq!(*status.asked.lock().unwrap(), vec![vec![b], active]);
    }

    #[tokio::test]
    async fn no_params_resolve_to_no_filter_without_asking_authorization() {
        let a = Id::new_v7();
        let filters = filters(readable_in(&[a]), FakeActivation::default(), Arc::default());
        let refused_scope = Caller {
            user_id: Uuid::now_v7(),
            scope: Some(Id::new_v7()),
        };

        let applied = filters
            .resolve(refused_scope, read(), &ContributedFilterParams::default())
            .await
            .unwrap();

        assert!(applied.is_empty());
    }

    #[tokio::test]
    async fn the_subquery_lands_inside_the_org_guard() {
        let a = Id::new_v7();
        let applied = filters(
            readable_in(&[a]),
            FakeActivation::default().active_in(key("chore"), [a]),
            Arc::default(),
        )
        .resolve(
            caller(),
            read(),
            &params(&[("chore", "status", &["late'); DROP TABLE x; --"])]),
        )
        .await
        .unwrap();

        let mut qb: QueryBuilder<'_, Postgres> =
            QueryBuilder::new("SELECT x.id FROM stock_items x WHERE TRUE");
        applied.push_where(&mut qb, "x.id", "x.organization_id");
        let sql = qb.into_sql();

        assert_eq!(
            sql,
            "SELECT x.id FROM stock_items x WHERE TRUE AND (x.organization_id = ANY($1) AND x.id IN (SELECT s.item_id FROM chore_item_states s WHERE s.status = ANY($2)))"
        );
        assert!(!sql.contains("DROP"));
    }
}
