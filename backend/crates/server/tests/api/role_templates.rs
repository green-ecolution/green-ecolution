use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use domain::{
    authorization::{Action, Permission, ResourceKey},
    module::ModuleKey,
    role::{RoleTemplateCatalog, RoleTemplateDeclaration, TemplateChange},
};
use server::{
    infra::pg_role_templates::PgRoleTemplates, service::role_templates::core_declaration,
};
use sqlx::PgPool;
use testkit::{ROOT_ORG_ID, insert_org};
use uuid::Uuid;

use crate::helpers::spawn_app;

const THING: ResourceKey = ResourceKey::declare("thing");
const KEY: &str = "alpha_role";

fn catalog(actions: &[Action]) -> RoleTemplateCatalog {
    let declaration = if actions.is_empty() {
        RoleTemplateDeclaration::new()
    } else {
        RoleTemplateDeclaration::new().template(
            KEY,
            "Alpha",
            "Alpha things",
            actions.iter().map(|a| Permission::new(THING, *a)),
        )
    };
    RoleTemplateCatalog::new(
        core_declaration(),
        [(ModuleKey::new("alpha").unwrap(), vec![THING], declaration)],
    )
    .unwrap()
}

fn v1() -> RoleTemplateCatalog {
    catalog(&[Action::Read])
}

fn v2() -> RoleTemplateCatalog {
    catalog(&[Action::Read, Action::Update])
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

async fn reconcile(pool: &PgPool, catalog: &RoleTemplateCatalog) -> Vec<TemplateChange> {
    PgRoleTemplates::new(pool.clone())
        .reconcile(catalog)
        .await
        .unwrap()
        .into_iter()
        .map(|(_, change)| change)
        .collect()
}

async fn org_ids(pool: &PgPool) -> Vec<Uuid> {
    sqlx::query_scalar("SELECT id FROM organizations ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// `(organization_id, name, sorted permissions)` of every row carrying the key.
async fn keyed_rows(pool: &PgPool) -> Vec<(Option<Uuid>, String, Vec<String>)> {
    sqlx::query_as(
        "SELECT organization_id, name,
                (SELECT coalesce(array_agg(p ORDER BY p), '{}') FROM unnest(permissions) p)
         FROM roles WHERE template_key = $1
         ORDER BY organization_id NULLS FIRST",
    )
    .bind(KEY)
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn copy_of(pool: &PgPool, org: Uuid) -> Option<(Uuid, Vec<String>)> {
    sqlx::query_as(
        "SELECT id, (SELECT coalesce(array_agg(p ORDER BY p), '{}') FROM unnest(permissions) p)
         FROM roles WHERE organization_id = $1 AND template_key = $2",
    )
    .bind(org)
    .bind(KEY)
    .fetch_optional(pool)
    .await
    .unwrap()
}

async fn set_permissions(pool: &PgPool, role: Uuid, permissions: &[&str]) {
    sqlx::query("UPDATE roles SET permissions = $2 WHERE id = $1")
        .bind(role)
        .bind(strings(permissions))
        .execute(pool)
        .await
        .unwrap();
}

type RoleRow = (
    Uuid,
    Option<Uuid>,
    String,
    Option<String>,
    Option<String>,
    Vec<String>,
    DateTime<Utc>,
);

async fn snapshot(pool: &PgPool) -> Vec<RoleRow> {
    sqlx::query_as(
        "SELECT id, organization_id, name, description, template_key, permissions, updated_at
         FROM roles ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_new_template_is_copied_into_every_organization() {
    let app = spawn_app().await;
    insert_org(&app, ROOT_ORG_ID, "One").await;
    insert_org(&app, ROOT_ORG_ID, "Two").await;

    let changes = PgRoleTemplates::new(app.db_pool.clone())
        .reconcile(&v1())
        .await
        .unwrap();

    assert!(
        changes
            .iter()
            .any(|(key, change)| key.as_str() == KEY && *change == TemplateChange::Create)
    );
    let rows = keyed_rows(&app.db_pool).await;
    let orgs = org_ids(&app.db_pool).await;
    assert_eq!(orgs.len(), 3);
    assert_eq!(rows.len(), orgs.len() + 1);
    assert_eq!(rows[0], (None, "Alpha".into(), strings(&["thing:read"])));
    for org in orgs {
        assert_eq!(
            copy_of(&app.db_pool, org).await.map(|(_, p)| p),
            Some(strings(&["thing:read"]))
        );
    }
}

#[tokio::test]
async fn a_second_reconcile_changes_nothing() {
    let app = spawn_app().await;
    insert_org(&app, ROOT_ORG_ID, "One").await;
    reconcile(&app.db_pool, &v1()).await;
    let before = snapshot(&app.db_pool).await;

    let changes = reconcile(&app.db_pool, &v1()).await;

    assert!(changes.iter().all(|c| *c == TemplateChange::Unchanged));
    assert_eq!(snapshot(&app.db_pool).await, before);
}

#[tokio::test]
async fn a_deleted_copy_is_not_restored() {
    let app = spawn_app().await;
    let x = insert_org(&app, ROOT_ORG_ID, "X").await;
    let y = insert_org(&app, ROOT_ORG_ID, "Y").await;
    reconcile(&app.db_pool, &v1()).await;
    let (x_copy, _) = copy_of(&app.db_pool, x).await.unwrap();
    let (y_copy, _) = copy_of(&app.db_pool, y).await.unwrap();
    sqlx::query("DELETE FROM roles WHERE id = $1")
        .bind(x_copy)
        .execute(&app.db_pool)
        .await
        .unwrap();
    sqlx::query("UPDATE roles SET name = 'Renamed', template_key = NULL WHERE id = $1")
        .bind(y_copy)
        .execute(&app.db_pool)
        .await
        .unwrap();

    reconcile(&app.db_pool, &v1()).await;

    let x_roles: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM roles WHERE organization_id = $1 AND name IN ('Alpha', 'Renamed')",
    )
    .bind(x)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(x_roles, 0);
    let y_names: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM roles WHERE organization_id = $1 AND name IN ('Alpha', 'Renamed')",
    )
    .bind(y)
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(y_names, strings(&["Renamed"]));
}

#[tokio::test]
async fn an_extension_reaches_unedited_copies() {
    let app = spawn_app().await;
    insert_org(&app, ROOT_ORG_ID, "One").await;
    reconcile(&app.db_pool, &v1()).await;

    let changes = reconcile(&app.db_pool, &v2()).await;

    assert!(changes.contains(&TemplateChange::Extend {
        previous: BTreeSet::from(["thing:read".to_string()]),
        next: BTreeSet::from(["thing:read".to_string(), "thing:update".to_string()]),
    }));
    let rows = keyed_rows(&app.db_pool).await;
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|(_, _, p)| *p == strings(&["thing:read", "thing:update"]))
    );
}

#[tokio::test]
async fn an_edited_copy_is_not_extended() {
    let app = spawn_app().await;
    let a = insert_org(&app, ROOT_ORG_ID, "A").await;
    let b = insert_org(&app, ROOT_ORG_ID, "B").await;
    reconcile(&app.db_pool, &v1()).await;
    let (a_copy, _) = copy_of(&app.db_pool, a).await.unwrap();
    let (b_copy, _) = copy_of(&app.db_pool, b).await.unwrap();
    set_permissions(&app.db_pool, a_copy, &["thing:read", "sensor:read"]).await;
    set_permissions(&app.db_pool, b_copy, &[]).await;

    reconcile(&app.db_pool, &v2()).await;

    assert_eq!(
        copy_of(&app.db_pool, a).await.unwrap().1,
        strings(&["sensor:read", "thing:read"])
    );
    assert_eq!(
        copy_of(&app.db_pool, b).await.unwrap().1,
        Vec::<String>::new()
    );
    assert_eq!(
        copy_of(&app.db_pool, ROOT_ORG_ID).await.unwrap().1,
        strings(&["thing:read", "thing:update"])
    );
}

#[tokio::test]
async fn a_shrunk_declaration_removes_nothing() {
    let app = spawn_app().await;
    insert_org(&app, ROOT_ORG_ID, "One").await;
    reconcile(&app.db_pool, &v2()).await;
    let before = snapshot(&app.db_pool).await;

    let changes = reconcile(&app.db_pool, &v1()).await;
    assert!(changes.iter().all(|c| *c == TemplateChange::Unchanged));
    assert_eq!(snapshot(&app.db_pool).await, before);

    reconcile(&app.db_pool, &catalog(&[])).await;
    assert_eq!(snapshot(&app.db_pool).await, before);
    assert_eq!(keyed_rows(&app.db_pool).await.len(), 3);
}

#[tokio::test]
async fn an_organization_using_the_name_keeps_its_role() {
    let app = spawn_app().await;
    let x = insert_org(&app, ROOT_ORG_ID, "X").await;
    let own = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO roles (id, organization_id, name, description, permissions)
         VALUES ($1, $2, 'Alpha', 'mine', $3)",
    )
    .bind(own)
    .bind(x)
    .bind(strings(&["sensor:read"]))
    .execute(&app.db_pool)
    .await
    .unwrap();

    reconcile(&app.db_pool, &v1()).await;

    let rows: Vec<(Uuid, Option<String>, Vec<String>)> = sqlx::query_as(
        "SELECT id, template_key, permissions FROM roles WHERE organization_id = $1 AND name = 'Alpha'",
    )
    .bind(x)
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(rows, vec![(own, None, strings(&["sensor:read"]))]);
    assert!(copy_of(&app.db_pool, x).await.is_none());
}

#[tokio::test]
async fn concurrent_reconciles_copy_once() {
    let app = spawn_app().await;
    insert_org(&app, ROOT_ORG_ID, "One").await;
    insert_org(&app, ROOT_ORG_ID, "Two").await;
    let catalog = v1();
    let store_a = PgRoleTemplates::new(app.db_pool.clone());
    let store_b = PgRoleTemplates::new(app.db_pool.clone());

    let (a, b) = tokio::join!(store_a.reconcile(&catalog), store_b.reconcile(&catalog));

    a.unwrap();
    b.unwrap();
    let rows = keyed_rows(&app.db_pool).await;
    let orgs = org_ids(&app.db_pool).await;
    assert_eq!(rows.iter().filter(|(org, _, _)| org.is_none()).count(), 1);
    for org in orgs {
        assert_eq!(
            rows.iter().filter(|(o, _, _)| *o == Some(org)).count(),
            1,
            "organization {org} has not exactly one copy"
        );
    }
}

#[tokio::test]
async fn the_running_app_reconciled_the_core_templates() {
    let app = spawn_app().await;
    let templates: serde_json::Value = app
        .get("/api/v1/roles/templates")
        .await
        .json()
        .await
        .unwrap();

    for declared in catalog(&[]).templates() {
        let stored = templates
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["template_key"] == declared.key.as_str())
            .unwrap_or_else(|| panic!("template {} is missing", declared.key.as_str()));
        let stored: BTreeSet<String> = stored["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap().to_string())
            .collect();
        let expected: BTreeSet<String> =
            declared.permissions.iter().map(|p| p.to_string()).collect();
        assert!(
            stored.is_superset(&expected),
            "{} lacks {:?}",
            declared.key.as_str(),
            expected.difference(&stored).collect::<Vec<_>>()
        );
    }
}
