use serde_json::{Value, json};
use uuid::Uuid;

use crate::helpers::spawn_with_auth;
use testkit::{
    ROOT_ORG_ID, TestApp, auth::AuthHarness, seed_user_in_org, seed_user_with_permissions,
    set_module,
};

const PERMISSIONS: &[&str] = &[
    "tree:create",
    "tree:read",
    "tree:update",
    "tree:delete",
    "tree_cluster:create",
    "tree_cluster:read",
    "tree_cluster:update",
    "tree_cluster:delete",
    "watering_plan:read",
    "sensor:read",
    "vehicle:read",
];

struct Fixture {
    app: TestApp,
    tenant: Uuid,
    token: String,
    tree: String,
    cluster: String,
}

fn tree_payload(number: &str) -> Value {
    json!({
        "species": "Quercus robur", "number": number, "planting_year": 2024,
        "latitude": 54.79, "longitude": 9.44, "description": ""
    })
}

fn cluster_payload(tree_ids: &[&str]) -> Value {
    json!({
        "name": "Access Cluster", "address": "Am Testfeld 1", "description": "",
        "soil_condition": "Su3", "tree_ids": tree_ids,
    })
}

async fn created_id(resp: reqwest::Response) -> String {
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    body["id"].as_str().unwrap().to_string()
}

async fn fixture_in(harness: &AuthHarness, app: TestApp) -> Fixture {
    let (tenant, token) = seed_user_with_permissions(harness, &app, "Access", PERMISSIONS).await;
    let tree = created_id(
        app.post_json_with_bearer("/api/v1/trees", &tree_payload("ACC-001"), &token)
            .await,
    )
    .await;
    let clustered_tree = created_id(
        app.post_json_with_bearer("/api/v1/trees", &tree_payload("ACC-002"), &token)
            .await,
    )
    .await;
    let cluster = created_id(
        app.post_json_with_bearer(
            "/api/v1/irrigation/clusters",
            &cluster_payload(&[clustered_tree.as_str()]),
            &token,
        )
        .await,
    )
    .await;
    Fixture {
        app,
        tenant,
        token,
        tree,
        cluster,
    }
}

async fn switched_on() -> (AuthHarness, Fixture) {
    let (harness, app) = spawn_with_auth().await;
    let fixture = fixture_in(&harness, app).await;
    (harness, fixture)
}

async fn switched_off() -> (AuthHarness, Fixture) {
    let (harness, fixture) = switched_on().await;
    set_module(&fixture.app, fixture.tenant, "irrigation", true, false).await;
    (harness, fixture)
}

impl Fixture {
    async fn get(&self, path: &str) -> reqwest::Response {
        self.app.get_with_bearer(path, &self.token).await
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
async fn lists_are_empty_while_irrigation_is_off() {
    let (_harness, f) = switched_off().await;

    for path in [
        "/api/v1/irrigation/clusters",
        "/api/v1/irrigation/clusters/markers",
        "/api/v1/irrigation/clusters/boundaries",
    ] {
        let body = json_of(f.get(path).await).await;
        assert_eq!(body["data"].as_array().unwrap().len(), 0, "{path}");
    }
    let statistics = json_of(f.get("/api/v1/irrigation/clusters/statistics").await).await;
    assert_eq!(statistics["total"], 0);
}

#[tokio::test]
async fn details_read_as_not_found_while_irrigation_is_off() {
    let (_harness, f) = switched_off().await;
    for path in [
        format!("/api/v1/irrigation/clusters/{}", f.cluster),
        format!("/api/v1/irrigation/clusters/{}/sensor-ids", f.cluster),
        format!("/api/v1/irrigation/clusters/{}/soil-moisture", f.cluster),
    ] {
        assert_eq!(f.get(&path).await.status(), 404, "{path}");
    }
    assert_module_disabled(
        f.get(&format!(
            "/api/v1/targets/irrigation/cluster/{}/comments",
            f.cluster
        ))
        .await,
    )
    .await;
}

#[tokio::test]
async fn writes_are_refused_while_irrigation_is_off() {
    let (_harness, f) = switched_off().await;
    let app = &f.app;
    let token = f.token.as_str();

    for resp in [
        app.post_json_with_bearer("/api/v1/irrigation/clusters", &cluster_payload(&[]), token)
            .await,
        app.put_json_with_bearer(
            &format!("/api/v1/irrigation/clusters/{}", f.cluster),
            &cluster_payload(&[]),
            token,
        )
        .await,
        app.delete_with_bearer(&format!("/api/v1/irrigation/clusters/{}", f.cluster), token)
            .await,
    ] {
        assert_module_disabled(resp).await;
    }
    let clusters: i64 = sqlx::query_scalar("SELECT count(*) FROM irrigation_clusters")
        .fetch_one(&f.app.db_pool)
        .await
        .unwrap();
    assert_eq!(clusters, 1);
}

async fn patch_organization(f: &Fixture, path: &str, org: Uuid) -> reqwest::Response {
    reqwest::Client::new()
        .patch(format!("{}{path}", f.app.address))
        .bearer_auth(&f.token)
        .json(&json!({ "organization_id": org }))
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn cluster_writes_and_transfers_without_read_are_not_found() {
    let (harness, f) = switched_on().await;
    let (_, token) = seed_user_in_org(
        &harness,
        &f.app,
        f.tenant,
        "Cluster writer",
        &["tree_cluster:update", "tree_cluster:delete"],
    )
    .await;
    let client = reqwest::Client::new();
    let patch = |path: String| {
        client
            .patch(format!("{}{path}", f.app.address))
            .bearer_auth(&token)
            .json(&json!({ "organization_id": f.tenant }))
            .send()
    };

    let put = f
        .app
        .put_json_with_bearer(
            &format!("/api/v1/irrigation/clusters/{}", f.cluster),
            &cluster_payload(&[]),
            &token,
        )
        .await;
    assert_eq!(put.status(), 404);
    let delete = f
        .app
        .delete_with_bearer(
            &format!("/api/v1/irrigation/clusters/{}", f.cluster),
            &token,
        )
        .await;
    assert_eq!(delete.status(), 404);
    assert_eq!(
        patch(format!(
            "/api/v1/irrigation/clusters/{}/organization",
            f.cluster
        ))
        .await
        .unwrap()
        .status(),
        404
    );
}

#[tokio::test]
async fn transferring_a_visible_cluster_is_module_disabled() {
    let (_harness, f) = switched_off().await;
    let own = ROOT_ORG_ID;

    assert_module_disabled(
        patch_organization(
            &f,
            &format!("/api/v1/irrigation/clusters/{}/organization", f.cluster),
            own,
        )
        .await,
    )
    .await;
}

/// A second organization below the root in which the fixture's caller may
/// update trees and clusters, with irrigation released but switched off.
async fn target_without_irrigation(f: &Fixture) -> Uuid {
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
    .bind(vec![
        "tree:update".to_string(),
        "tree_cluster:update".to_string(),
    ])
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
    set_module(&f.app, target, "irrigation", true, false).await;
    target
}

#[tokio::test]
async fn a_tree_transfer_is_gated_by_trees_not_by_irrigation() {
    let (_harness, f) = switched_on().await;
    let target = target_without_irrigation(&f).await;

    let resp = patch_organization(
        &f,
        &format!("/api/v1/trees/{}/organization", f.tree),
        target,
    )
    .await;
    assert_eq!(resp.status(), 204, "{}", resp.text().await.unwrap());
}

#[tokio::test]
async fn a_cluster_transfer_needs_irrigation_in_the_target() {
    let (_harness, f) = switched_on().await;
    let target = target_without_irrigation(&f).await;

    assert_module_disabled(
        patch_organization(
            &f,
            &format!("/api/v1/irrigation/clusters/{}/organization", f.cluster),
            target,
        )
        .await,
    )
    .await;
    let owner: Uuid =
        sqlx::query_scalar("SELECT organization_id FROM irrigation_clusters WHERE id = $1::uuid")
            .bind(&f.cluster)
            .fetch_one(&f.app.db_pool)
            .await
            .unwrap();
    assert_eq!(owner, f.tenant);
}

#[tokio::test]
async fn the_evaluation_counts_nothing_while_irrigation_is_off() {
    let (_harness, f) = switched_on().await;
    let before = json_of(f.get("/api/v1/irrigation/evaluation").await).await;
    assert_eq!(before["tree_count"], 2);
    assert_eq!(before["treecluster_count"], 1);

    set_module(&f.app, f.tenant, "irrigation", true, false).await;
    let after = json_of(f.get("/api/v1/irrigation/evaluation").await).await;
    assert_eq!(after["tree_count"], 0);
    assert_eq!(after["treecluster_count"], 0);
}

#[tokio::test]
async fn everything_answers_403_while_irrigation_is_locked() {
    let (_harness, f) = switched_on().await;
    set_module(&f.app, f.tenant, "irrigation", false, true).await;
    assert_module_disabled(f.get("/api/v1/irrigation/clusters").await).await;
    assert_module_disabled(
        f.get(&format!("/api/v1/irrigation/clusters/{}", f.cluster))
            .await,
    )
    .await;
}

#[tokio::test]
async fn trees_stay_usable_while_irrigation_is_off() {
    let (_harness, f) = switched_on().await;
    set_module(&f.app, f.tenant, "irrigation", true, false).await;

    let list = json_of(f.get("/api/v1/trees").await).await;
    assert_eq!(list["data"].as_array().unwrap().len(), 2);
    let created = f
        .app
        .post_json_with_bearer("/api/v1/trees", &tree_payload("ACC-003"), &f.token)
        .await;
    assert_eq!(created.status(), 201);
    assert_eq!(f.tree_count().await, 3);
    assert_eq!(
        f.get(&format!("/api/v1/irrigation/clusters/{}", f.cluster))
            .await
            .status(),
        404
    );
}

#[tokio::test]
async fn irrigation_works_as_before_while_switched_on() {
    let (_harness, f) = switched_on().await;
    let list = json_of(f.get("/api/v1/trees").await).await;
    assert_eq!(list["data"].as_array().unwrap().len(), 2);
    assert_eq!(
        f.get(&format!("/api/v1/trees/{}", f.tree)).await.status(),
        200
    );
    assert_eq!(
        f.get(&format!("/api/v1/irrigation/clusters/{}", f.cluster))
            .await
            .status(),
        200
    );
}
