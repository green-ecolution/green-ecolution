use serde_json::{Value, json};
use uuid::Uuid;

use crate::helpers::spawn_with_auth;
use testkit::{
    ROOT_ORG_ID, TestApp, auth::AuthHarness, seed_user_in_org, seed_user_with_permissions,
    set_module,
};

const KEY: &str = "trees";

const PERMISSIONS: &[&str] = &["tree:create", "tree:read", "tree:update", "tree:delete"];

struct Fixture {
    app: TestApp,
    tenant: Uuid,
    token: String,
    tree: String,
}

fn tree_payload(number: &str) -> Value {
    json!({
        "species": "Quercus robur", "number": number, "planting_year": 2024,
        "latitude": 54.79, "longitude": 9.44, "description": ""
    })
}

async fn created_id(resp: reqwest::Response) -> String {
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    body["id"].as_str().unwrap().to_string()
}

async fn switched_on() -> (AuthHarness, Fixture) {
    let (harness, app) = spawn_with_auth().await;
    let (tenant, token) = seed_user_with_permissions(&harness, &app, "Access", PERMISSIONS).await;
    let tree = created_id(
        app.post_json_with_bearer("/api/v1/trees", &tree_payload("ACC-001"), &token)
            .await,
    )
    .await;
    created_id(
        app.post_json_with_bearer("/api/v1/trees", &tree_payload("ACC-002"), &token)
            .await,
    )
    .await;
    let fixture = Fixture {
        app,
        tenant,
        token,
        tree,
    };
    (harness, fixture)
}

async fn switched_off() -> (AuthHarness, Fixture) {
    let (harness, fixture) = switched_on().await;
    set_module(&fixture.app, fixture.tenant, KEY, true, false).await;
    (harness, fixture)
}

impl Fixture {
    async fn get(&self, path: &str) -> reqwest::Response {
        self.app.get_with_bearer(path, &self.token).await
    }

    async fn patch_organization(&self, token: &str, org: Uuid) -> reqwest::Response {
        reqwest::Client::new()
            .patch(format!(
                "{}/api/v1/trees/{}/organization",
                self.app.address, self.tree
            ))
            .bearer_auth(token)
            .json(&json!({ "organization_id": org }))
            .send()
            .await
            .unwrap()
    }

    async fn tree_count(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM trees WHERE organization_id = $1")
            .bind(self.tenant)
            .fetch_one(&self.app.db_pool)
            .await
            .unwrap()
    }
}

async fn json_of(resp: reqwest::Response) -> Value {
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

async fn assert_module_disabled(resp: reqwest::Response) {
    assert_eq!(resp.status(), 403);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "module.disabled");
}

#[tokio::test]
async fn a_tenant_with_only_trees_manages_trees() {
    let (_harness, f) = switched_on().await;

    let list = json_of(f.get("/api/v1/trees").await).await;
    assert_eq!(list["data"].as_array().unwrap().len(), 2);
    assert_eq!(
        f.get(&format!("/api/v1/trees/{}", f.tree)).await.status(),
        200
    );
    let created = f
        .app
        .post_json_with_bearer("/api/v1/trees", &tree_payload("ACC-003"), &f.token)
        .await;
    assert_eq!(created.status(), 201);
    assert_eq!(f.tree_count().await, 3);
}

#[tokio::test]
async fn lists_are_empty_while_trees_is_off() {
    let (_harness, f) = switched_off().await;

    for path in [
        "/api/v1/trees",
        "/api/v1/trees/markers?bbox=54.78,9.40,54.81,9.46",
        "/api/v1/trees/nearest?lat=54.79&lng=9.44",
    ] {
        let body = json_of(f.get(path).await).await;
        assert_eq!(body["data"].as_array().unwrap().len(), 0, "{path}");
    }
    let years = json_of(f.get("/api/v1/trees/planting-years").await).await;
    assert_eq!(years.as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn a_tree_reads_as_not_found_while_trees_is_off() {
    let (_harness, f) = switched_off().await;
    assert_eq!(
        f.get(&format!("/api/v1/trees/{}", f.tree)).await.status(),
        404
    );
}

#[tokio::test]
async fn writes_are_refused_while_trees_is_off() {
    let (_harness, f) = switched_off().await;
    let app = &f.app;
    let token = f.token.as_str();

    for resp in [
        app.post_json_with_bearer("/api/v1/trees", &tree_payload("ACC-NEW"), token)
            .await,
        app.put_json_with_bearer(
            &format!("/api/v1/trees/{}", f.tree),
            &tree_payload("ACC-001"),
            token,
        )
        .await,
        app.delete_with_bearer(&format!("/api/v1/trees/{}", f.tree), token)
            .await,
        f.patch_organization(token, ROOT_ORG_ID).await,
    ] {
        assert_module_disabled(resp).await;
    }
    assert_eq!(f.tree_count().await, 2);
}

#[tokio::test]
async fn a_write_without_read_is_not_found() {
    let (harness, f) = switched_on().await;
    let (_, token) = seed_user_in_org(
        &harness,
        &f.app,
        f.tenant,
        "Writer",
        &["tree:update", "tree:delete"],
    )
    .await;

    let put = f
        .app
        .put_json_with_bearer(
            &format!("/api/v1/trees/{}", f.tree),
            &tree_payload("ACC-001"),
            &token,
        )
        .await;
    assert_eq!(put.status(), 404);
    let delete = f
        .app
        .delete_with_bearer(&format!("/api/v1/trees/{}", f.tree), &token)
        .await;
    assert_eq!(delete.status(), 404);
    assert_eq!(f.patch_organization(&token, f.tenant).await.status(), 404);
    assert_eq!(f.tree_count().await, 2);
}

#[tokio::test]
async fn a_transfer_needs_trees_in_the_target() {
    let (_harness, f) = switched_on().await;
    let target: Uuid = sqlx::query_scalar(
        "INSERT INTO organizations (id, parent_id, name)
         VALUES (gen_random_uuid(), $1, 'Target') RETURNING id",
    )
    .bind(ROOT_ORG_ID)
    .fetch_one(&f.app.db_pool)
    .await
    .unwrap();
    let role: Uuid = sqlx::query_scalar(
        "INSERT INTO roles (id, organization_id, name, permissions)
         VALUES (gen_random_uuid(), $1, 'Target-Rolle', $2) RETURNING id",
    )
    .bind(target)
    .bind(vec!["tree:update".to_string()])
    .fetch_one(&f.app.db_pool)
    .await
    .unwrap();
    let caller: Uuid = sqlx::query_scalar(
        "SELECT user_id FROM role_assignments ra JOIN roles r ON r.id = ra.role_id
         WHERE r.organization_id = $1 LIMIT 1",
    )
    .bind(f.tenant)
    .fetch_one(&f.app.db_pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO role_assignments (user_id, role_id) VALUES ($1, $2)")
        .bind(caller)
        .bind(role)
        .execute(&f.app.db_pool)
        .await
        .unwrap();
    set_module(&f.app, target, KEY, true, false).await;

    assert_module_disabled(f.patch_organization(&f.token, target).await).await;
}

#[tokio::test]
async fn everything_answers_403_while_trees_is_locked() {
    let (_harness, f) = switched_on().await;
    set_module(&f.app, f.tenant, KEY, false, true).await;
    assert_module_disabled(f.get("/api/v1/trees").await).await;
    assert_module_disabled(f.get(&format!("/api/v1/trees/{}", f.tree)).await).await;
}
