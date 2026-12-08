//! List sorts a task module registers on the objects of the inventory it
//! builds on. The inventory orders its own list by them, so pagination stays
//! right; on the wire one is the value `<task key>.<name>` of the list's
//! `sort` parameter, beside the inventory's own sort names (see
//! [`ListSort`]).
//!
//! Errors, both 400: `sort.unknown` for a `<task key>.<name>` no module
//! registered on the object kind, `sort.inactive` when the task is active in
//! no organization the caller may read the objects in. A value that is
//! neither one of the inventory's own names nor `<task key>.<name>` with a
//! valid key is rejected by the query extractor
//! (`request.malformed_query_parameter`).

use std::{
    fmt,
    sync::{Arc, OnceLock},
};

use async_trait::async_trait;
use domain::{
    Id, RepositoryError,
    authorization::{Caller, Permission},
    module::{ModuleActivationReader, ModuleKey},
    organization::Organization,
};
use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, Error as _, IntoDeserializer},
};
use sqlx::{Postgres, QueryBuilder};
use utoipa::{
    PartialSchema,
    openapi::{
        RefOr, Schema,
        schema::{ObjectBuilder, OneOfBuilder, Type},
    },
};
use uuid::Uuid;

use super::contributed::{PushFn, active_where_visible};
use crate::{error::ServiceError, lifecycle::ObjectKindRef, ports::Authorizer};

const ALIAS: &str = "contributed_sort";

/// A `SELECT <object id> AS id, <key> AS sort_key …` the kit joins with
/// `LEFT JOIN`, so objects without a row still appear, sorted last.
///
/// At most one row per object, or the object shows up once per row. The key
/// may be any expression of an orderable type (a `CASE` for an enum's own
/// order, a timestamp, a joined name). Same invariant as
/// [`super::Predicate`]: the text the closure pushes is written in this
/// repository, never taken from a request; every value goes through
/// `push_bind`.
pub struct ObjectSortSubquery {
    push: PushFn,
}

impl ObjectSortSubquery {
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
pub trait ObjectSort: Send + Sync {
    /// The part after the dot in `<task key>.<name>`.
    fn name(&self) -> &'static str;

    /// `orgs` are the organizations the sort may judge objects in; the kit
    /// already leaves the key of every object outside them empty, but
    /// restricting the subquery by `orgs` keeps it small.
    async fn subquery(&self, orgs: &[Id<Organization>])
    -> Result<ObjectSortSubquery, ServiceError>;
}

#[derive(Clone)]
pub struct RegisteredSort {
    pub object: ObjectKindRef,
    /// The module that registered the sort, not the object's.
    pub module: ModuleKey,
    pub sort: Arc<dyn ObjectSort>,
}

#[derive(Debug, thiserror::Error)]
#[error("the object sorts are already installed")]
pub struct SortsAlreadyInstalled;

/// Filled once after every module is built: an inventory gets its sort
/// handle before the tasks built on it register their sorts.
#[derive(Clone, Default)]
pub struct SortRegistry(Arc<OnceLock<Vec<RegisteredSort>>>);

impl SortRegistry {
    pub fn installed(sorts: Vec<RegisteredSort>) -> Self {
        let registry = Self::default();
        let _ = registry.0.set(sorts);
        registry
    }

    pub fn install(&self, sorts: Vec<RegisteredSort>) -> Result<(), SortsAlreadyInstalled> {
        self.0.set(sorts).map_err(|_| SortsAlreadyInstalled)
    }
}

/// `<task key>.<name>` as sent in `sort`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContributedSortKey {
    pub module: ModuleKey,
    pub name: String,
}

impl fmt::Display for ContributedSortKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.module, self.name)
    }
}

/// The `sort` query parameter of a list that takes contributed sorts: one of
/// the inventory's own names (`T`, usually a unit enum) or `<task key>.<name>`.
/// Declare the field `#[param(nullable, schema_with = ListSort::<T>::schema)]`
/// (with `utoipa::PartialSchema` in scope; `inline` fails for a generic
/// type): the schema is `T`'s or a dotted string, since the task names are
/// only known at startup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListSort<T> {
    Own(T),
    Contributed(ContributedSortKey),
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for ListSort<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        let Some((module, name)) = raw.split_once('.') else {
            return T::deserialize(raw.into_deserializer()).map(Self::Own);
        };
        let module = ModuleKey::new(module).map_err(D::Error::custom)?;
        if name.is_empty() {
            return Err(D::Error::custom(format!(
                "sort {raw:?} names no sort after the module"
            )));
        }
        Ok(Self::Contributed(ContributedSortKey {
            module,
            name: name.to_owned(),
        }))
    }
}

impl<T: PartialSchema> PartialSchema for ListSort<T> {
    fn schema() -> RefOr<Schema> {
        OneOfBuilder::new()
            .item(T::schema())
            .item(
                ObjectBuilder::new()
                    .schema_type(Type::String)
                    .pattern(Some(r"^[a-z][a-z0-9_]*\..+$"))
                    .description(Some(
                        "A sort another module contributes, as `<module key>.<name>`.",
                    )),
            )
            .into()
    }
}

/// One resolved contributed sort, ready for [`super::ListSpec::contributed_sort`].
pub struct AppliedSort {
    pub(crate) orgs: Vec<Uuid>,
    pub(crate) subquery: ObjectSortSubquery,
}

impl AppliedSort {
    /// ` LEFT JOIN (<subquery>) contributed_sort ON … AND <org> = ANY($orgs)`.
    pub(super) fn push_join(
        &self,
        qb: &mut QueryBuilder<'_, Postgres>,
        id_expr: &str,
        org_expr: &str,
    ) {
        qb.push(" LEFT JOIN (");
        self.subquery.push(qb);
        qb.push(") ")
            .push(ALIAS)
            .push(" ON ")
            .push(ALIAS)
            .push(".id = ")
            .push(id_expr)
            .push(" AND ")
            .push(org_expr)
            .push(" = ANY(")
            .push_bind(self.orgs.clone())
            .push(")");
    }

    pub(super) fn key_expr() -> String {
        format!("{ALIAS}.sort_key")
    }
}

/// The sorts registered on one object kind of the inventory holding it.
#[derive(Clone)]
pub struct ObjectSorts {
    object: ObjectKindRef,
    authorization: Arc<dyn Authorizer>,
    activation: Arc<dyn ModuleActivationReader>,
    registry: SortRegistry,
}

impl ObjectSorts {
    pub fn new(
        object: ObjectKindRef,
        authorization: Arc<dyn Authorizer>,
        activation: Arc<dyn ModuleActivationReader>,
        registry: SortRegistry,
    ) -> Self {
        Self {
            object,
            authorization,
            activation,
            registry,
        }
    }

    /// `read` is the inventory resource's read permission. An unknown sort
    /// answers 400 `sort.unknown`, one whose module is active in no
    /// organization the caller may read in 400 `sort.inactive`.
    pub async fn resolve(
        &self,
        caller: Caller,
        read: Permission,
        key: &ContributedSortKey,
    ) -> Result<AppliedSort, ServiceError> {
        let installed = self.registry.0.get().ok_or_else(|| {
            RepositoryError::Internal("object sorts used before startup installed them".into())
        })?;
        let registered = installed
            .iter()
            .find(|s| {
                s.object == self.object && s.module == key.module && s.sort.name() == key.name
            })
            .ok_or_else(|| ServiceError::UnknownSort {
                param: key.to_string(),
            })?;
        let visible = self.authorization.visible_orgs_for(caller, read).await?;
        let orgs =
            active_where_visible(&visible, self.activation.as_ref(), &registered.module).await?;
        if orgs.is_empty() {
            return Err(ServiceError::SortInactive {
                module: registered.module.to_string(),
            });
        }
        let subquery = registered.sort.subquery(&orgs).await?;
        Ok(AppliedSort {
            orgs: orgs.iter().map(Id::value).collect(),
            subquery,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, sync::Mutex};

    use domain::{
        authorization::{AccessContext, Action, EffectivePermissions, OrgHierarchy, ResourceKey},
        target::TargetKind,
    };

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

    fn sort_key(module: &str, name: &str) -> ContributedSortKey {
        ContributedSortKey {
            module: key(module),
            name: name.to_owned(),
        }
    }

    /// Writes the chore due subquery and records the organizations it was
    /// asked for.
    #[derive(Default)]
    struct Due {
        asked: Mutex<Vec<Vec<Id<Organization>>>>,
    }

    #[async_trait]
    impl ObjectSort for Due {
        fn name(&self) -> &'static str {
            "due"
        }

        async fn subquery(
            &self,
            orgs: &[Id<Organization>],
        ) -> Result<ObjectSortSubquery, ServiceError> {
            self.asked.lock().unwrap().push(orgs.to_vec());
            Ok(ObjectSortSubquery::new(|qb| {
                qb.push("SELECT s.item_id AS id, s.due_at AS sort_key FROM chore_item_states s");
            }))
        }
    }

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

    fn sorts_on(
        object: ObjectKindRef,
        authorizer: FakeAuthorizer,
        activation: FakeActivation,
        due: Arc<Due>,
    ) -> ObjectSorts {
        ObjectSorts::new(
            object,
            Arc::new(authorizer),
            Arc::new(activation),
            SortRegistry::installed(vec![RegisteredSort {
                object: items(),
                module: key("chore"),
                sort: due,
            }]),
        )
    }

    fn sorts(authorizer: FakeAuthorizer, activation: FakeActivation, due: Arc<Due>) -> ObjectSorts {
        sorts_on(items(), authorizer, activation, due)
    }

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum OwnSort {
        Number,
        PlantedAt,
    }

    fn parsed(raw: &str) -> Result<ListSort<OwnSort>, serde::de::value::Error> {
        ListSort::deserialize(
            IntoDeserializer::<serde::de::value::Error>::into_deserializer(raw.to_owned()),
        )
    }

    #[test]
    fn a_plain_name_is_the_inventory_own_sort() {
        assert_eq!(parsed("number").unwrap(), ListSort::Own(OwnSort::Number));
        assert_eq!(
            parsed("planted_at").unwrap(),
            ListSort::Own(OwnSort::PlantedAt)
        );
        assert!(parsed("colour").is_err());
    }

    #[test]
    fn a_dotted_name_is_a_contributed_sort_with_a_valid_module_key() {
        assert_eq!(
            parsed("chore.due").unwrap(),
            ListSort::Contributed(sort_key("chore", "due"))
        );
        for bad in ["Chore.due", "chore.", ".due"] {
            assert!(parsed(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_schema_offers_the_own_names_and_dotted_strings() {
        #[derive(utoipa::ToSchema)]
        #[allow(dead_code)]
        enum Own {
            Number,
        }

        let json = serde_json::to_string(&ListSort::<Own>::schema()).unwrap();

        assert!(json.contains("oneOf"), "{json}");
        assert!(json.contains("Number"), "{json}");
        assert!(json.contains(r#"^[a-z][a-z0-9_]*\\..+$"#), "{json}");
    }

    #[tokio::test]
    async fn an_unknown_sort_is_sort_unknown() {
        let a = Id::new_v7();
        let sorts = sorts(
            readable_in(&[a]),
            FakeActivation::default().active_in(key("chore"), [a]),
            Arc::default(),
        );

        for (module, name) in [("chore", "colour"), ("other", "due")] {
            let err = sorts
                .resolve(caller(), read(), &sort_key(module, name))
                .await
                .err()
                .unwrap();

            assert!(
                matches!(err, ServiceError::UnknownSort { ref param } if param == &format!("{module}.{name}")),
                "{err}"
            );
        }
    }

    #[tokio::test]
    async fn a_sort_on_another_object_kind_is_unknown() {
        let a = Id::new_v7();
        let shelf = ObjectKindRef {
            module: key("stock"),
            kind: TargetKind::new("shelf").unwrap(),
        };
        let sorts = sorts_on(
            shelf,
            readable_in(&[a]),
            FakeActivation::default().active_in(key("chore"), [a]),
            Arc::default(),
        );

        let err = sorts
            .resolve(caller(), read(), &sort_key("chore", "due"))
            .await
            .err()
            .unwrap();

        assert!(matches!(err, ServiceError::UnknownSort { .. }), "{err}");
    }

    #[tokio::test]
    async fn a_task_active_nowhere_visible_is_sort_inactive() {
        let (a, b) = (Id::new_v7(), Id::new_v7());
        let sorts = sorts(
            readable_in(&[a]),
            FakeActivation::default().active_in(key("chore"), [b]),
            Arc::default(),
        );

        let err = sorts
            .resolve(caller(), read(), &sort_key("chore", "due"))
            .await
            .err()
            .unwrap();

        assert!(
            matches!(err, ServiceError::SortInactive { ref module } if module == "chore"),
            "{err}"
        );
    }

    #[tokio::test]
    async fn orgs_are_visible_and_active_intersected() {
        let (a, b, c) = (Id::new_v7(), Id::new_v7(), Id::new_v7());
        let activation = || FakeActivation::default().active_in(key("chore"), [b, c]);
        let due = Arc::new(Due::default());

        let restricted = sorts(readable_in(&[a, b]), activation(), due.clone())
            .resolve(caller(), read(), &sort_key("chore", "due"))
            .await
            .unwrap();
        let bypass = sorts(FakeAuthorizer::unrestricted(), activation(), due.clone())
            .resolve(caller(), read(), &sort_key("chore", "due"))
            .await
            .unwrap();

        assert_eq!(restricted.orgs, vec![b.value()]);
        let mut expected = vec![b.value(), c.value()];
        expected.sort();
        assert_eq!(bypass.orgs, expected);
        let mut active = vec![b, c];
        active.sort();
        assert_eq!(*due.asked.lock().unwrap(), vec![vec![b], active]);
    }

    #[tokio::test]
    async fn the_join_guards_the_key_by_organization() {
        let a = Id::new_v7();
        let applied = sorts(
            readable_in(&[a]),
            FakeActivation::default().active_in(key("chore"), [a]),
            Arc::default(),
        )
        .resolve(caller(), read(), &sort_key("chore", "due"))
        .await
        .unwrap();

        let mut qb: QueryBuilder<'_, Postgres> =
            QueryBuilder::new("SELECT x.id FROM stock_items x");
        applied.push_join(&mut qb, "x.id", "x.organization_id");

        assert_eq!(
            qb.into_sql(),
            "SELECT x.id FROM stock_items x LEFT JOIN (SELECT s.item_id AS id, s.due_at AS sort_key FROM chore_item_states s) contributed_sort ON contributed_sort.id = x.id AND x.organization_id = ANY($1)"
        );
    }
}
