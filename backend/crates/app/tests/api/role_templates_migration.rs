use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use sqlx::PgPool;
use testkit::{TestApp, spawn_on_history};

use crate::helpers::BEFORE_ROLE_TEMPLATE_KEYS;

const UNKEYED_ORG: &str = "01980000-0000-7000-8000-0000000000c1";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct RoleRow {
    organization: Option<String>,
    name: String,
    description: Option<String>,
    template_key: Option<String>,
    permissions: BTreeSet<String>,
}

#[derive(sqlx::FromRow)]
struct StoredRole {
    organization_id: Option<String>,
    name: String,
    description: Option<String>,
    template_key: Option<String>,
    permissions: Vec<String>,
}

async fn snapshot(pool: &PgPool) -> BTreeSet<RoleRow> {
    let rows: Vec<StoredRole> = sqlx::query_as(
        "SELECT organization_id::text, name, description, template_key, permissions FROM roles",
    )
    .fetch_all(pool)
    .await
    .expect("read roles");
    rows.into_iter()
        .map(|row| RoleRow {
            organization: row.organization_id,
            name: row.name,
            description: row.description,
            template_key: row.template_key,
            permissions: row.permissions.into_iter().collect(),
        })
        .collect()
}

async fn spawn_migrated(extra_seed: &'static str) -> (TestApp, BTreeSet<RoleRow>) {
    let before = Arc::new(Mutex::new(BTreeSet::new()));
    let app = spawn_on_history(
        app::modules::registered(),
        &app::history::ARCHIVE,
        BEFORE_ROLE_TEMPLATE_KEYS,
        async |pool: &PgPool| {
            sqlx::raw_sql(include_str!("role_templates_migration_seed.sql"))
                .execute(pool)
                .await
                .expect("seed roles");
            if !extra_seed.is_empty() {
                sqlx::raw_sql(extra_seed)
                    .execute(pool)
                    .await
                    .expect("extra seed");
            }
            *before.lock().expect("lock") = snapshot(pool).await;
        },
    )
    .await;
    let before = before.lock().expect("lock").clone();
    (app, before)
}

#[tokio::test]
async fn reconcile_keeps_every_role_as_migrated() {
    let (app, before) = spawn_migrated("").await;
    let after = snapshot(&app.db_pool).await;

    let key_of_name: BTreeMap<String, String> = before
        .iter()
        .filter(|r| r.organization.is_none())
        .filter_map(|r| Some((r.name.clone(), r.template_key.clone()?)))
        .collect();
    let expected: BTreeSet<RoleRow> = before
        .into_iter()
        .map(|mut row| {
            if row.organization.as_deref() == Some(UNKEYED_ORG) {
                row.template_key = Some(key_of_name[&row.name].clone());
            }
            row
        })
        .collect();

    assert_eq!(
        after.difference(&expected).collect::<Vec<_>>(),
        Vec::<&RoleRow>::new(),
        "rows that are new or changed"
    );
    assert_eq!(
        expected.difference(&after).collect::<Vec<_>>(),
        Vec::<&RoleRow>::new(),
        "rows that are gone or changed"
    );
    assert!(
        after
            .iter()
            .any(|r| r.name == "Fahrdienst" && r.template_key.is_none()),
        "hand-made role stays unkeyed"
    );
}

#[tokio::test]
async fn declarations_equal_the_migrated_templates() {
    // Pre-reconcile rows: after start the stored permissions would already follow the declarations.
    let (_app, before) = spawn_migrated("").await;
    let templates: BTreeMap<String, RoleRow> = before
        .into_iter()
        .filter(|r| r.organization.is_none())
        .filter_map(|r| Some((r.template_key.clone()?, r)))
        .collect();

    let modules = app::modules::registered();
    let catalog = server::service::role_templates::build_catalog(&modules).expect("catalog");

    let declared: BTreeSet<&str> = catalog.templates().iter().map(|t| t.key.as_str()).collect();
    let stored: BTreeSet<&str> = templates.keys().map(String::as_str).collect();
    assert_eq!(declared, stored, "declared keys vs keyed template rows");

    for declared in catalog.templates() {
        let key = declared.key.as_str();
        let row = &templates[key];
        let permissions: BTreeSet<String> =
            declared.permissions.iter().map(|p| p.to_string()).collect();
        assert_eq!(row.permissions, permissions, "permissions of {key}");
        assert_eq!(row.name, declared.name.as_str(), "name of {key}");
        assert_eq!(
            row.description.as_deref(),
            declared.description.as_ref().map(|d| d.as_str()),
            "description of {key}"
        );
    }
}

#[tokio::test]
async fn a_database_without_module_templates_gets_them_back() {
    let (app, before) = spawn_migrated(
        "DELETE FROM roles WHERE template_key = 'waste_collection' OR name = 'Abfallsammlung';",
    )
    .await;
    assert!(
        before
            .iter()
            .all(|r| r.template_key.as_deref() != Some("waste_collection")),
        "seed removed every waste_collection row"
    );

    let modules = app::modules::registered();
    let catalog = server::service::role_templates::build_catalog(&modules).expect("catalog");
    let declared: BTreeSet<String> = catalog
        .get("waste_collection")
        .expect("declared")
        .permissions
        .iter()
        .map(|p| p.to_string())
        .collect();

    let after = snapshot(&app.db_pool).await;
    let templates: Vec<_> = after
        .iter()
        .filter(|r| {
            r.organization.is_none() && r.template_key.as_deref() == Some("waste_collection")
        })
        .collect();
    assert_eq!(templates.len(), 1, "template row is back");
    assert_eq!(templates[0].permissions, declared);

    let (organizations,): (i64,) = sqlx::query_as("SELECT count(*) FROM organizations")
        .fetch_one(&app.db_pool)
        .await
        .expect("count organizations");
    let copies: Vec<_> = after
        .iter()
        .filter(|r| {
            r.organization.is_some() && r.template_key.as_deref() == Some("waste_collection")
        })
        .collect();
    assert_eq!(
        copies.len() as i64,
        organizations,
        "one copy per organization: {:?}",
        copies.iter().map(|c| &c.organization).collect::<Vec<_>>()
    );
    assert!(copies.iter().all(|c| c.permissions == declared));
}
