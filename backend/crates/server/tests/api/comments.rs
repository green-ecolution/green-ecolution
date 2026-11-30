use serde_json::json;
use uuid::Uuid;

use crate::helpers::{insert_thing, spawn_active_with_auth};
use testkit::{
    TestApp, seed_user_with_permissions, seed_user_with_permissions_and_id,
    test_module::{KEY, THING_KIND, THING_LOAD},
};

const THING_PERMS: &[&str] = &[
    "test_module_thing:read",
    "test_module_thing:create",
    "test_module_thing:update",
];

fn comments_url(app: &TestApp, thing: &str) -> String {
    format!(
        "{}/api/v1/targets/{KEY}/{THING_KIND}/{thing}/comments",
        app.address
    )
}

fn comment_url(app: &TestApp, thing: &str, comment: &str) -> String {
    format!("{}/{comment}", comments_url(app, thing))
}

async fn create_thing(app: &TestApp, org: Uuid) -> String {
    insert_thing(app, org, "Kommentar-Ding").await.to_string()
}

const PLAN_PERMS: &[&str] = &[
    "test_module_plan:read",
    "test_module_plan:create",
    "test_module_plan:update",
    "vehicle:read",
    "vehicle:create",
];

fn transporter_payload() -> serde_json::Value {
    json!({
        "number_plate": format!("FL-GE {}", &Uuid::new_v4().to_string()[..8]),
        "description": "Sammelwagen",
        "capacities": { THING_LOAD: 5000.0 },
        "model": "MAN TGS",
        "availability": "available",
        "type": "transporter",
        "driving_license": "C",
        "height": 3.2, "width": 2.5, "length": 8.0, "weight": 12000.0
    })
}

/// Creates a transporter and a plan owned by `org`, and returns the plan id.
/// `stops` stays empty — the comment tests do not need a stop.
async fn create_plan(app: &TestApp, token: &str, org: Uuid) -> String {
    let client = reqwest::Client::new();
    let transporter: serde_json::Value = client
        .post(format!("{}/api/v1/vehicles", app.address))
        .bearer_auth(token)
        .json(&transporter_payload())
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let transporter_id = transporter["id"].as_str().unwrap();

    let created: serde_json::Value = client
        .post(format!("{}/api/v1/plans", app.address))
        .bearer_auth(token)
        .json(&json!({
            "date": "2026-09-15T08:00:00Z",
            "description": "Kommentar-Plan",
            "transporter_id": transporter_id,
            "module": KEY,
            "stops": [],
            "user_ids": [],
            "organization_id": org,
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    created["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn creates_and_lists_a_target_comment() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Kommentar Org", THING_PERMS).await;
    let thing = create_thing(&app, org).await;
    let client = reqwest::Client::new();

    let created = client
        .post(comments_url(&app, &thing))
        .bearer_auth(&token)
        .json(&json!({ "body": "  Deckel klemmt noch  " }))
        .send()
        .await
        .unwrap();
    assert_eq!(created.status(), 201);
    let created: serde_json::Value = created.json().await.unwrap();
    assert_eq!(created["body"], "Deckel klemmt noch");
    assert!(created["created_at"].as_str().is_some());

    let list: serde_json::Value = client
        .get(comments_url(&app, &thing))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    assert_eq!(list["pagination"]["total_records"], 1);
    assert_eq!(list["data"][0]["body"], "Deckel klemmt noch");
    assert_eq!(list["data"][0]["id"], created["id"]);
    assert_eq!(list["data"][0]["author_id"], created["author_id"]);
}

#[tokio::test]
async fn created_comment_carries_the_authors_display_name() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token, user_id) =
        seed_user_with_permissions_and_id(&harness, &app, "Autorenname", THING_PERMS).await;
    harness
        .mock_identity_lookups(&[(user_id, "tbz-autor")])
        .await;
    let thing = create_thing(&app, org).await;

    let created: serde_json::Value = reqwest::Client::new()
        .post(comments_url(&app, &thing))
        .bearer_auth(&token)
        .json(&json!({ "body": "wer war das" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(created["author_name"], "Test tbz-autor");

    let list: serde_json::Value = reqwest::Client::new()
        .get(comments_url(&app, &thing))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["data"][0]["author_name"], "Test tbz-autor");
}

#[tokio::test]
async fn creates_and_lists_a_plan_comment() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(&harness, &app, "Plan Org", PLAN_PERMS).await;
    let plan_id = create_plan(&app, &token, org).await;
    let client = reqwest::Client::new();

    let created = client
        .post(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(&token)
        .json(&json!({ "body": "Ladefläche war nur halb voll" }))
        .send()
        .await
        .unwrap();
    assert_eq!(created.status(), 201);

    let list: serde_json::Value = client
        .get(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["pagination"]["total_records"], 1);
    assert_eq!(list["data"][0]["body"], "Ladefläche war nur halb voll");
}

#[tokio::test]
async fn target_comments_are_not_visible_on_another_target() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(&harness, &app, "Zwei Dinge", THING_PERMS).await;
    let first = create_thing(&app, org).await;
    let second = create_thing(&app, org).await;
    let client = reqwest::Client::new();

    let posted = client
        .post(comments_url(&app, &first))
        .bearer_auth(&token)
        .json(&json!({ "body": "nur hier" }))
        .send()
        .await
        .unwrap();
    assert_eq!(posted.status(), 201);

    let list: serde_json::Value = client
        .get(comments_url(&app, &second))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["pagination"]["total_records"], 0);
}

/// `ValidationError` (which `CommentBody::new` returns on an empty/whitespace
/// body) maps to 400 everywhere in this codebase (see
/// `http/v1/error.rs::validation_tests`), not 422 — there is nothing
/// comment-specific about that mapping.
#[tokio::test]
async fn rejects_empty_body_with_400() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(&harness, &app, "Leerer Text", THING_PERMS).await;
    let thing = create_thing(&app, org).await;

    let response = reqwest::Client::new()
        .post(comments_url(&app, &thing))
        .bearer_auth(&token)
        .json(&json!({ "body": "   " }))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 400);
    let body: serde_json::Value = response.json().await.unwrap();
    assert!(
        body["error"].as_str().is_some(),
        "error bodies must be JSON"
    );
    assert_eq!(body["validation"]["key"], "comment.body.empty");
}

#[tokio::test]
async fn create_only_requires_read_permission_on_the_parent() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Nur Lesen", &["test_module_thing:read"]).await;
    let thing = create_thing(&app, org).await;

    let response = reqwest::Client::new()
        .post(comments_url(&app, &thing))
        .bearer_auth(&token)
        .json(&json!({ "body": "darf ich jetzt" }))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 201);
    let created: serde_json::Value = response.json().await.unwrap();

    let list: serde_json::Value = reqwest::Client::new()
        .get(comments_url(&app, &thing))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["pagination"]["total_records"], 1);
    assert_eq!(list["data"][0]["id"], created["id"]);
}

#[tokio::test]
async fn foreign_org_gets_404_on_list_and_create() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org_a, _token_a) = seed_user_with_permissions(&harness, &app, "Org A", THING_PERMS).await;
    let (_org_b, token_b) = seed_user_with_permissions(
        &harness,
        &app,
        "Org B",
        &["test_module_thing:read", "test_module_thing:update"],
    )
    .await;
    let thing = create_thing(&app, org_a).await;
    let client = reqwest::Client::new();

    let list = client
        .get(comments_url(&app, &thing))
        .bearer_auth(&token_b)
        .send()
        .await
        .unwrap();
    assert_eq!(list.status(), 404);

    let create = client
        .post(comments_url(&app, &thing))
        .bearer_auth(&token_b)
        .json(&json!({ "body": "fremd" }))
        .send()
        .await
        .unwrap();
    assert_eq!(create.status(), 404);
}

#[tokio::test]
async fn unknown_parent_gets_404() {
    let (harness, app) = spawn_active_with_auth().await;
    let (_org, token) =
        seed_user_with_permissions(&harness, &app, "Unbekannt", &["test_module_thing:read"]).await;
    let missing = Uuid::now_v7().to_string();

    let response = reqwest::Client::new()
        .get(comments_url(&app, &missing))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 404);
}

#[tokio::test]
async fn list_is_newest_first_and_paginated() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(&harness, &app, "Sortierung", THING_PERMS).await;
    let thing = create_thing(&app, org).await;
    let client = reqwest::Client::new();

    for body in ["eins", "zwei", "drei"] {
        client
            .post(comments_url(&app, &thing))
            .bearer_auth(&token)
            .json(&json!({ "body": body }))
            .send()
            .await
            .unwrap();
    }

    let first_page: serde_json::Value = client
        .get(format!("{}?page=1&per_page=2", comments_url(&app, &thing)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(first_page["pagination"]["total_records"], 3);
    assert_eq!(first_page["data"].as_array().unwrap().len(), 2);
    assert_eq!(first_page["data"][0]["body"], "drei");
    assert_eq!(first_page["data"][1]["body"], "zwei");

    let second_page: serde_json::Value = client
        .get(format!("{}?page=2&per_page=2", comments_url(&app, &thing)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(second_page["data"].as_array().unwrap().len(), 1);
    assert_eq!(second_page["data"][0]["body"], "eins");
}

/// Seeds a second user in an existing org with the given permissions and
/// returns their token. Used to test that only the author may edit or delete.
async fn seed_second_user_in_org(
    harness: &testkit::auth::AuthHarness,
    app: &TestApp,
    org: Uuid,
    role_name: &str,
    permissions: &[&str],
) -> String {
    let permissions: Vec<String> = permissions.iter().map(|p| p.to_string()).collect();
    let role_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO roles (id, organization_id, name, permissions)
           VALUES (gen_random_uuid(), $1, $2, $3)
           RETURNING id"#,
        org,
        role_name,
        &permissions,
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    let user_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)"#,
        user_id,
        org
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO role_assignments (user_id, role_id) VALUES ($1, $2)"#,
        user_id,
        role_id
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    harness.sign_token(json!({ "sub": user_id.to_string() }))
}

async fn post_comment(app: &TestApp, token: &str, thing: &str, body: &str) -> String {
    let created: serde_json::Value = reqwest::Client::new()
        .post(comments_url(app, thing))
        .bearer_auth(token)
        .json(&json!({ "body": body }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    created["id"].as_str().unwrap().to_owned()
}

async fn post_plan_comment(app: &TestApp, token: &str, plan_id: &str, body: &str) -> String {
    let created: serde_json::Value = reqwest::Client::new()
        .post(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(token)
        .json(&json!({ "body": body }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    created["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn author_deletes_own_comment_without_delete_permission() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Autor löscht", THING_PERMS).await;
    let thing = create_thing(&app, org).await;
    let comment_id = post_comment(&app, &token, &thing, "weg damit").await;
    let client = reqwest::Client::new();

    let response = client
        .delete(comment_url(&app, &thing, &comment_id))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 204);

    let list: serde_json::Value = client
        .get(comments_url(&app, &thing))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["pagination"]["total_records"], 0);
}

#[tokio::test]
async fn deleting_twice_gets_404() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Doppelt löschen", THING_PERMS).await;
    let thing = create_thing(&app, org).await;
    let comment_id = post_comment(&app, &token, &thing, "einmalig").await;
    let client = reqwest::Client::new();
    let url = comment_url(&app, &thing, &comment_id);

    assert_eq!(
        client
            .delete(&url)
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .status(),
        204
    );
    assert_eq!(
        client
            .delete(&url)
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
}

#[tokio::test]
async fn only_the_author_may_delete_a_target_comment() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, author_token) =
        seed_user_with_permissions(&harness, &app, "Fremdlöschung", THING_PERMS).await;
    let thing = create_thing(&app, org).await;
    let comment_id = post_comment(&app, &author_token, &thing, "nicht deiner").await;
    let client = reqwest::Client::new();
    let url = comment_url(&app, &thing, &comment_id);

    let reader_token =
        seed_second_user_in_org(&harness, &app, org, "Reader", &["test_module_thing:read"]).await;
    assert_eq!(
        client
            .delete(&url)
            .bearer_auth(&reader_token)
            .send()
            .await
            .unwrap()
            .status(),
        403
    );

    let moderator_token = seed_second_user_in_org(
        &harness,
        &app,
        org,
        "Moderator",
        &["test_module_thing:read", "test_module_thing:delete"],
    )
    .await;
    assert_eq!(
        client
            .delete(&url)
            .bearer_auth(&moderator_token)
            .send()
            .await
            .unwrap()
            .status(),
        403
    );

    let list: serde_json::Value = client
        .get(comments_url(&app, &thing))
        .bearer_auth(&author_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["pagination"]["total_records"], 1);
}

#[tokio::test]
async fn comment_id_of_another_parent_gets_404() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Falscher Elternpfad", THING_PERMS).await;
    let first = create_thing(&app, org).await;
    let second = create_thing(&app, org).await;
    let comment_id = post_comment(&app, &token, &first, "gehört zu first").await;
    let client = reqwest::Client::new();

    let response = client
        .delete(comment_url(&app, &second, &comment_id))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);

    let list: serde_json::Value = client
        .get(comments_url(&app, &first))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["pagination"]["total_records"], 1);
}

#[tokio::test]
async fn plan_comment_can_be_deleted_by_its_author() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(&harness, &app, "Plan löschen", PLAN_PERMS).await;
    let plan_id = create_plan(&app, &token, org).await;
    let client = reqwest::Client::new();

    let created: serde_json::Value = client
        .post(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(&token)
        .json(&json!({ "body": "Plan-Notiz" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let comment_id = created["id"].as_str().unwrap();

    let response = client
        .delete(format!(
            "{}/api/v1/plans/{plan_id}/comments/{comment_id}",
            app.address
        ))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 204);
}

#[tokio::test]
async fn create_plan_comment_only_requires_read_permission_on_the_parent() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Plan Nur Lesen",
        &[
            "test_module_plan:read",
            "test_module_plan:create",
            "vehicle:read",
            "vehicle:create",
        ],
    )
    .await;
    let plan_id = create_plan(&app, &token, org).await;

    let response = reqwest::Client::new()
        .post(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(&token)
        .json(&json!({ "body": "darf ich jetzt" }))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 201);
    let created: serde_json::Value = response.json().await.unwrap();

    let list: serde_json::Value = reqwest::Client::new()
        .get(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["pagination"]["total_records"], 1);
    assert_eq!(list["data"][0]["id"], created["id"]);
}

#[tokio::test]
async fn only_the_author_may_delete_a_plan_comment() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, author_token) =
        seed_user_with_permissions(&harness, &app, "Plan Fremdlöschung", PLAN_PERMS).await;
    let plan_id = create_plan(&app, &author_token, org).await;
    let comment_id = post_plan_comment(&app, &author_token, &plan_id, "nicht deiner").await;
    let client = reqwest::Client::new();
    let url = format!(
        "{}/api/v1/plans/{plan_id}/comments/{comment_id}",
        app.address
    );

    let reader_token = seed_second_user_in_org(
        &harness,
        &app,
        org,
        "Plan Reader",
        &["test_module_plan:read"],
    )
    .await;
    assert_eq!(
        client
            .delete(&url)
            .bearer_auth(&reader_token)
            .send()
            .await
            .unwrap()
            .status(),
        403
    );

    let moderator_token = seed_second_user_in_org(
        &harness,
        &app,
        org,
        "Plan Moderator",
        &["test_module_plan:read", "test_module_plan:delete"],
    )
    .await;
    assert_eq!(
        client
            .delete(&url)
            .bearer_auth(&moderator_token)
            .send()
            .await
            .unwrap()
            .status(),
        403
    );

    let list: serde_json::Value = client
        .get(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(&author_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["pagination"]["total_records"], 1);
}

#[tokio::test]
async fn deleting_a_plan_removes_its_comments() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Plan entfernen",
        &[
            "test_module_plan:read",
            "test_module_plan:create",
            "test_module_plan:update",
            "test_module_plan:delete",
            "vehicle:read",
            "vehicle:create",
        ],
    )
    .await;
    let plan_id = create_plan(&app, &token, org).await;
    let client = reqwest::Client::new();

    let commented = client
        .post(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(&token)
        .json(&json!({ "body": "verschwindet mit dem plan" }))
        .send()
        .await
        .unwrap();
    assert_eq!(commented.status(), 201);

    let deleted = client
        .delete(format!("{}/api/v1/plans/{plan_id}", app.address))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), 204);

    let remaining: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!: i64" FROM comments
           WHERE subject_type = 'plan' AND subject_id = $1"#,
        Uuid::parse_str(&plan_id).unwrap()
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(remaining, 0);
}

#[tokio::test]
async fn author_edits_own_target_comment() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Autor bearbeitet", THING_PERMS).await;
    let thing = create_thing(&app, org).await;
    let comment_id = post_comment(&app, &token, &thing, "erste fassung").await;
    let client = reqwest::Client::new();

    let response = client
        .put(comment_url(&app, &thing, &comment_id))
        .bearer_auth(&token)
        .json(&json!({ "body": "zweite fassung" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let updated: serde_json::Value = response.json().await.unwrap();
    assert_eq!(updated["body"], "zweite fassung");
    assert!(updated["edited_at"].as_str().is_some());

    let list: serde_json::Value = client
        .get(comments_url(&app, &thing))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["data"][0]["body"], "zweite fassung");
    assert!(list["data"][0]["edited_at"].as_str().is_some());
}

#[tokio::test]
async fn author_edits_own_plan_comment() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Plan bearbeiten", PLAN_PERMS).await;
    let plan_id = create_plan(&app, &token, org).await;
    let comment_id = post_plan_comment(&app, &token, &plan_id, "erste fassung").await;
    let client = reqwest::Client::new();

    let response = client
        .put(format!(
            "{}/api/v1/plans/{plan_id}/comments/{comment_id}",
            app.address
        ))
        .bearer_auth(&token)
        .json(&json!({ "body": "zweite fassung" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let updated: serde_json::Value = response.json().await.unwrap();
    assert_eq!(updated["body"], "zweite fassung");
    assert!(updated["edited_at"].as_str().is_some());

    let list: serde_json::Value = client
        .get(format!("{}/api/v1/plans/{plan_id}/comments", app.address))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["data"][0]["body"], "zweite fassung");
    assert!(list["data"][0]["edited_at"].as_str().is_some());
}

#[tokio::test]
async fn non_author_with_delete_permission_cannot_edit_a_target_comment() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, author_token) =
        seed_user_with_permissions(&harness, &app, "Kein Moderieren beim Edit", THING_PERMS).await;
    let thing = create_thing(&app, org).await;
    let comment_id = post_comment(&app, &author_token, &thing, "nicht deiner").await;

    let moderator_token = seed_second_user_in_org(
        &harness,
        &app,
        org,
        "Moderator ohne Editrecht",
        &["test_module_thing:read", "test_module_thing:delete"],
    )
    .await;

    let response = reqwest::Client::new()
        .put(comment_url(&app, &thing, &comment_id))
        .bearer_auth(&moderator_token)
        .json(&json!({ "body": "fremdbearbeitung" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
}

#[tokio::test]
async fn non_author_with_delete_permission_cannot_edit_a_plan_comment() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, author_token) =
        seed_user_with_permissions(&harness, &app, "Plan kein Moderieren", PLAN_PERMS).await;
    let plan_id = create_plan(&app, &author_token, org).await;
    let comment_id = post_plan_comment(&app, &author_token, &plan_id, "nicht deiner").await;

    let moderator_token = seed_second_user_in_org(
        &harness,
        &app,
        org,
        "Plan Moderator ohne Editrecht",
        &["test_module_plan:read", "test_module_plan:delete"],
    )
    .await;

    let response = reqwest::Client::new()
        .put(format!(
            "{}/api/v1/plans/{plan_id}/comments/{comment_id}",
            app.address
        ))
        .bearer_auth(&moderator_token)
        .json(&json!({ "body": "fremdbearbeitung" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
}

#[tokio::test]
async fn editing_through_the_wrong_parent_gets_404_and_leaves_the_comment_unchanged() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Falscher Elternpfad beim Edit", THING_PERMS)
            .await;
    let first = create_thing(&app, org).await;
    let second = create_thing(&app, org).await;
    let comment_id = post_comment(&app, &token, &first, "gehört zu first").await;
    let client = reqwest::Client::new();

    let response = client
        .put(comment_url(&app, &second, &comment_id))
        .bearer_auth(&token)
        .json(&json!({ "body": "sollte nicht klappen" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);

    let list: serde_json::Value = client
        .get(comments_url(&app, &first))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["data"][0]["body"], "gehört zu first");
    assert!(list["data"][0]["edited_at"].is_null());
}

#[tokio::test]
async fn editing_an_unknown_comment_gets_404() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Unbekannter Kommentar beim Edit",
        THING_PERMS,
    )
    .await;
    let thing = create_thing(&app, org).await;
    let missing = Uuid::now_v7().to_string();

    let response = reqwest::Client::new()
        .put(comment_url(&app, &thing, &missing))
        .bearer_auth(&token)
        .json(&json!({ "body": "gibt es nicht" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);
}

#[tokio::test]
async fn editing_with_empty_body_gets_400() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Leerer Text beim Edit", THING_PERMS).await;
    let thing = create_thing(&app, org).await;
    let comment_id = post_comment(&app, &token, &thing, "wird geleert").await;

    let response = reqwest::Client::new()
        .put(comment_url(&app, &thing, &comment_id))
        .bearer_auth(&token)
        .json(&json!({ "body": "   " }))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 400);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["validation"]["key"], "comment.body.empty");
}

async fn target_comment_total(app: &TestApp, token: &str, thing: &str) -> u64 {
    let list: serde_json::Value = reqwest::Client::new()
        .get(comments_url(app, thing))
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    list["pagination"]["total_records"].as_u64().unwrap()
}

#[tokio::test]
async fn delete_for_target_removes_only_that_targets_comments() {
    let (harness, app) = spawn_active_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Kommentar Aufräumen Org",
        &["test_module_thing:read", "test_module_thing:create"],
    )
    .await;
    let doomed = create_thing(&app, org).await;
    let kept = create_thing(&app, org).await;
    post_comment(&app, &token, &doomed, "erster").await;
    post_comment(&app, &token, &doomed, "zweiter").await;
    post_comment(&app, &token, &kept, "bleibt").await;

    let target =
        domain::target::TargetRef::new(KEY, THING_KIND, Uuid::parse_str(&doomed).unwrap()).unwrap();
    let deleted = app
        .state
        .comment_service
        .delete_for_target(&target)
        .await
        .unwrap();

    assert_eq!(deleted, 2);
    assert_eq!(target_comment_total(&app, &token, &doomed).await, 0);
    assert_eq!(target_comment_total(&app, &token, &kept).await, 1);
}
