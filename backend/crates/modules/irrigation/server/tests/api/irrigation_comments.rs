use serde_json::json;
use uuid::Uuid;

use crate::helpers::spawn_with_auth;
use testkit::{TestApp, seed_user_with_permissions};

async fn create_cluster(app: &TestApp, token: &str, org: Uuid) -> String {
    let created: serde_json::Value = reqwest::Client::new()
        .post(format!("{}/api/v1/clusters", app.address))
        .bearer_auth(token)
        .json(&json!({
            "name": "Kommentar-Gruppe",
            "address": "Am Testfeld 1",
            "description": "",
            "soil_condition": "Su3",
            "tree_ids": [],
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

async fn post_comment(app: &TestApp, token: &str, cluster_id: &str, body: &str) -> String {
    let created: serde_json::Value = reqwest::Client::new()
        .post(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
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
async fn creates_and_lists_a_cluster_comment() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Kommentar Org",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let cluster_id = create_cluster(&app, &token, org).await;
    let client = reqwest::Client::new();

    let created = client
        .post(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
        .bearer_auth(&token)
        .json(&json!({ "body": "Boden war noch feucht" }))
        .send()
        .await
        .unwrap();
    assert_eq!(created.status(), 201);
    let created: serde_json::Value = created.json().await.unwrap();

    let list: serde_json::Value = client
        .get(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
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
async fn cluster_comments_are_not_visible_on_another_cluster() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Zwei Gruppen",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let first = create_cluster(&app, &token, org).await;
    let second = create_cluster(&app, &token, org).await;
    let client = reqwest::Client::new();

    let posted = client
        .post(format!("{}/api/v1/clusters/{first}/comments", app.address))
        .bearer_auth(&token)
        .json(&json!({ "body": "nur hier" }))
        .send()
        .await
        .unwrap();
    assert_eq!(posted.status(), 201);

    let list: serde_json::Value = client
        .get(format!("{}/api/v1/clusters/{second}/comments", app.address))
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
async fn commenting_a_cluster_needs_only_read_on_it() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Nur Lesen",
        &["tree_cluster:read", "tree_cluster:create"],
    )
    .await;
    let cluster_id = create_cluster(&app, &token, org).await;

    let response = reqwest::Client::new()
        .post(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
        .bearer_auth(&token)
        .json(&json!({ "body": "darf ich jetzt" }))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 201);
    let created: serde_json::Value = response.json().await.unwrap();

    let list: serde_json::Value = reqwest::Client::new()
        .get(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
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
async fn cluster_comments_of_a_foreign_organization_are_not_found() {
    let (harness, app) = spawn_with_auth().await;
    let (org_a, token_a) = seed_user_with_permissions(
        &harness,
        &app,
        "Org A",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let (_org_b, token_b) = seed_user_with_permissions(
        &harness,
        &app,
        "Org B",
        &["tree_cluster:read", "tree_cluster:update"],
    )
    .await;
    let cluster_id = create_cluster(&app, &token_a, org_a).await;
    let client = reqwest::Client::new();

    let list = client
        .get(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
        .bearer_auth(&token_b)
        .send()
        .await
        .unwrap();
    assert_eq!(list.status(), 404);

    let create = client
        .post(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
        .bearer_auth(&token_b)
        .json(&json!({ "body": "fremd" }))
        .send()
        .await
        .unwrap();
    assert_eq!(create.status(), 404);
}

#[tokio::test]
async fn comments_of_an_unknown_cluster_are_not_found() {
    let (harness, app) = spawn_with_auth().await;
    let (_org, token) =
        seed_user_with_permissions(&harness, &app, "Unbekannt", &["tree_cluster:read"]).await;
    let missing = Uuid::now_v7();

    let response = reqwest::Client::new()
        .get(format!(
            "{}/api/v1/clusters/{missing}/comments",
            app.address
        ))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 404);
}

#[tokio::test]
async fn author_deletes_own_cluster_comment() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Autor löscht",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let cluster_id = create_cluster(&app, &token, org).await;
    let comment_id = post_comment(&app, &token, &cluster_id, "weg damit").await;
    let client = reqwest::Client::new();

    let response = client
        .delete(format!(
            "{}/api/v1/clusters/{cluster_id}/comments/{comment_id}",
            app.address
        ))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 204);

    let list: serde_json::Value = client
        .get(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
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
async fn only_the_author_may_delete_a_cluster_comment() {
    let (harness, app) = spawn_with_auth().await;
    let (org, author_token) = seed_user_with_permissions(
        &harness,
        &app,
        "Fremdlöschung",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let cluster_id = create_cluster(&app, &author_token, org).await;
    let comment_id = post_comment(&app, &author_token, &cluster_id, "nicht deiner").await;
    let client = reqwest::Client::new();
    let url = format!(
        "{}/api/v1/clusters/{cluster_id}/comments/{comment_id}",
        app.address
    );

    let reader_token =
        seed_second_user_in_org(&harness, &app, org, "Reader", &["tree_cluster:read"]).await;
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
        &["tree_cluster:read", "tree_cluster:delete"],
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
        .get(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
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
async fn deleting_through_another_cluster_is_not_found() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Falscher Elternpfad",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let first = create_cluster(&app, &token, org).await;
    let second = create_cluster(&app, &token, org).await;
    let comment_id = post_comment(&app, &token, &first, "gehört zu first").await;
    let client = reqwest::Client::new();

    let response = client
        .delete(format!(
            "{}/api/v1/clusters/{second}/comments/{comment_id}",
            app.address
        ))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);

    let list: serde_json::Value = client
        .get(format!("{}/api/v1/clusters/{first}/comments", app.address))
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
async fn author_edits_own_cluster_comment() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Autor bearbeitet",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let cluster_id = create_cluster(&app, &token, org).await;
    let comment_id = post_comment(&app, &token, &cluster_id, "erste fassung").await;
    let client = reqwest::Client::new();

    let response = client
        .put(format!(
            "{}/api/v1/clusters/{cluster_id}/comments/{comment_id}",
            app.address
        ))
        .bearer_auth(&token)
        .json(&json!({ "body": "zweite fassung" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);

    let list: serde_json::Value = client
        .get(format!(
            "{}/api/v1/clusters/{cluster_id}/comments",
            app.address
        ))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["data"][0]["body"], "zweite fassung");
}

#[tokio::test]
async fn non_author_with_delete_permission_cannot_edit_a_cluster_comment() {
    let (harness, app) = spawn_with_auth().await;
    let (org, author_token) = seed_user_with_permissions(
        &harness,
        &app,
        "Kein Moderieren beim Edit",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let cluster_id = create_cluster(&app, &author_token, org).await;
    let comment_id = post_comment(&app, &author_token, &cluster_id, "nicht deiner").await;

    let moderator_token = seed_second_user_in_org(
        &harness,
        &app,
        org,
        "Moderator ohne Editrecht",
        &["tree_cluster:read", "tree_cluster:delete"],
    )
    .await;

    let response = reqwest::Client::new()
        .put(format!(
            "{}/api/v1/clusters/{cluster_id}/comments/{comment_id}",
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
async fn editing_through_another_cluster_is_not_found() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Falscher Elternpfad beim Edit",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let first = create_cluster(&app, &token, org).await;
    let second = create_cluster(&app, &token, org).await;
    let comment_id = post_comment(&app, &token, &first, "gehört zu first").await;
    let client = reqwest::Client::new();

    let response = client
        .put(format!(
            "{}/api/v1/clusters/{second}/comments/{comment_id}",
            app.address
        ))
        .bearer_auth(&token)
        .json(&json!({ "body": "sollte nicht klappen" }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);

    let list: serde_json::Value = client
        .get(format!("{}/api/v1/clusters/{first}/comments", app.address))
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
async fn deleting_a_cluster_removes_its_comments() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Gruppe entfernen",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
            "tree_cluster:delete",
        ],
    )
    .await;
    let cluster_id = create_cluster(&app, &token, org).await;
    post_comment(&app, &token, &cluster_id, "verschwindet mit").await;
    let client = reqwest::Client::new();

    let deleted = client
        .delete(format!("{}/api/v1/clusters/{cluster_id}", app.address))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), 204);

    let remaining: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!: i64" FROM comments
           WHERE subject_type = 'target' AND target_kind = 'cluster' AND subject_id = $1"#,
        Uuid::parse_str(&cluster_id).unwrap()
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(remaining, 0);
}

#[tokio::test]
async fn deleting_a_cluster_keeps_comments_of_other_clusters() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Nur eine Gruppe",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
            "tree_cluster:delete",
        ],
    )
    .await;
    let doomed = create_cluster(&app, &token, org).await;
    let kept = create_cluster(&app, &token, org).await;
    post_comment(&app, &token, &doomed, "geht").await;
    post_comment(&app, &token, &kept, "bleibt").await;

    let deleted = reqwest::Client::new()
        .delete(format!("{}/api/v1/clusters/{doomed}", app.address))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), 204);

    let remaining: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!: i64" FROM comments
           WHERE subject_type = 'target' AND target_kind = 'cluster' AND subject_id = $1"#,
        Uuid::parse_str(&kept).unwrap()
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(remaining, 1);
}
