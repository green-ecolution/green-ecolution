use crate::helpers::{spawn_app, spawn_with_auth};
use serde_json::json;
use testkit::{ROOT_ORG_ID, seed_user_with_permissions};
use uuid::Uuid;

async fn create_org(app: &testkit::TestApp, name: &str) -> String {
    let resp = app
        .post_json(
            "/api/v1/organizations",
            &json!({ "name": name, "parent_id": ROOT_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 201);
    resp.json::<serde_json::Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn create_role(app: &testkit::TestApp, org: &str, name: &str) -> String {
    let resp = app
        .post_json(
            &format!("/api/v1/organizations/{org}/roles"),
            &json!({ "name": name, "permissions": ["vehicle:read"] }),
        )
        .await;
    assert_eq!(resp.status(), 201);
    resp.json::<serde_json::Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn valid_body() -> serde_json::Value {
    serde_json::json!({
        "employee_id": "EMP-1",
        "phone_number": "+49 461 1",
        "avatar_url": "",
        "status": "absent",
        "driving_licenses": ["B", "CE"],
        "plan_selectable": true
    })
}

#[tokio::test]
async fn get_me_returns_the_authenticated_user() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/users/me").await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["username"], "ttester");
    assert_eq!(body["id"], "00000000-0000-0000-0000-000000000000");
    // Nothing seeded for the nil user, so the static fallback applies.
    assert!(body["organization"].is_null());
    assert_eq!(body["roles"], json!([]));
}

/// The login-free demo has no IdP, but the organization and roles of its
/// anonymous user must still come from the database — otherwise every
/// "your organization" default in the UI has nothing to work with.
#[tokio::test]
async fn get_me_reflects_the_seeded_profile_of_the_demo_user() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let role = create_role(&app, &org, "Gießtrupp").await;

    sqlx::query("INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)")
        .bind(Uuid::nil())
        .bind(Uuid::parse_str(&org).unwrap())
        .execute(&app.db_pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO role_assignments (user_id, role_id) VALUES ($1, $2)")
        .bind(Uuid::nil())
        .bind(Uuid::parse_str(&role).unwrap())
        .execute(&app.db_pool)
        .await
        .unwrap();

    let body: serde_json::Value = app.get("/api/v1/users/me").await.json().await.unwrap();

    assert_eq!(body["username"], "ttester");
    assert_eq!(body["organization"]["id"], org);
    assert_eq!(body["roles"][0]["id"], role);
}

#[tokio::test]
async fn update_user_returns_200_for_demo_user() {
    let app = spawn_app().await;

    let response = app
        .put_json(
            "/api/v1/users/00000000-0000-0000-0000-000000000000",
            &valid_body(),
        )
        .await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["username"], "ttester");
}

#[tokio::test]
async fn update_user_returns_404_for_unknown_user() {
    let app = spawn_app().await;

    let response = app
        .put_json(
            &format!("/api/v1/users/{}", uuid::Uuid::now_v7()),
            &valid_body(),
        )
        .await;

    assert_eq!(response.status().as_u16(), 404);
}

#[tokio::test]
async fn update_user_returns_400_for_invalid_avatar_url() {
    let app = spawn_app().await;

    let body = serde_json::json!({
        "avatar_url": "not a url",
        "status": "absent",
        "driving_licenses": [],
        "plan_selectable": true
    });
    let response = app
        .put_json("/api/v1/users/00000000-0000-0000-0000-000000000000", &body)
        .await;

    assert_eq!(response.status().as_u16(), 400);
}

#[tokio::test]
async fn update_user_returns_400_for_lettered_phone_number() {
    let app = spawn_app().await;

    let body = serde_json::json!({
        "phone_number": "0461 abc",
        "status": "absent",
        "driving_licenses": [],
        "plan_selectable": true
    });
    let response = app
        .put_json("/api/v1/users/00000000-0000-0000-0000-000000000000", &body)
        .await;

    assert_eq!(response.status().as_u16(), 400);
}

#[tokio::test]
async fn assign_and_revoke_role_via_api() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let role_id = create_role(&app, &org, "Gießtrupp").await;
    let user_id = Uuid::new_v4();

    // Creating the organization membership implicitly creates the user_profiles row.
    let resp = app
        .patch_json(
            &format!("/api/v1/users/{user_id}/organization"),
            &json!({ "organization_id": org }),
        )
        .await;
    assert_eq!(resp.status(), 200);

    let resp = app
        .post_json(
            &format!("/api/v1/users/{user_id}/roles"),
            &json!({ "role_id": role_id }),
        )
        .await;
    assert_eq!(resp.status(), 201);

    let roles: serde_json::Value = app
        .get(&format!("/api/v1/users/{user_id}/roles"))
        .await
        .json()
        .await
        .unwrap();
    assert!(
        roles
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == role_id.as_str())
    );

    let resp = app
        .delete(&format!("/api/v1/users/{user_id}/roles/{role_id}"))
        .await;
    assert_eq!(resp.status(), 204);

    let roles: serde_json::Value = app
        .get(&format!("/api/v1/users/{user_id}/roles"))
        .await
        .json()
        .await
        .unwrap();
    assert!(roles.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn assigning_a_role_from_a_different_organization_returns_422() {
    let app = spawn_app().await;
    let role_org = create_org(&app, "Rollen-Org").await;
    let target_org = create_org(&app, "Ziel-Org").await;
    let role_id = create_role(&app, &role_org, "Gießtrupp").await;
    let user_id = Uuid::new_v4();

    let resp = app
        .patch_json(
            &format!("/api/v1/users/{user_id}/organization"),
            &json!({ "organization_id": target_org }),
        )
        .await;
    assert_eq!(resp.status(), 200);

    let resp = app
        .post_json(
            &format!("/api/v1/users/{user_id}/roles"),
            &json!({ "role_id": role_id }),
        )
        .await;
    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "organization_mismatch.role_vs_user");

    // Side-effect assertion: role must not have been assigned.
    let assigned_roles: Vec<Uuid> = sqlx::query_scalar!(
        r#"SELECT role_id FROM role_assignments WHERE user_id = $1"#,
        user_id
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    let role_uuid = Uuid::parse_str(&role_id).unwrap();
    assert!(!assigned_roles.contains(&role_uuid));
}

#[tokio::test]
async fn assigning_an_org_scoped_role_to_a_user_without_an_organization_returns_422() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let role_id = create_role(&app, &org, "Gießtrupp").await;
    // Never given an organization via PATCH .../organization.
    let user_id = Uuid::new_v4();

    let resp = app
        .post_json(
            &format!("/api/v1/users/{user_id}/roles"),
            &json!({ "role_id": role_id }),
        )
        .await;
    assert_eq!(resp.status(), 422);

    let assigned_roles: Vec<Uuid> = sqlx::query_scalar!(
        r#"SELECT role_id FROM role_assignments WHERE user_id = $1"#,
        user_id
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert!(assigned_roles.is_empty());
}

#[tokio::test]
async fn list_users_accepts_pagination_query_params() {
    let app = spawn_app().await;
    // Regression: serde(flatten) over PaginationParams rejected numeric query
    // values ("invalid type: string \"1\", expected u64").
    let resp = app.get("/api/v1/users?page=1&per_page=100").await;
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn assigning_a_template_role_returns_409() {
    let app = spawn_app().await;
    let user_id = Uuid::new_v4();
    let template_id = testkit::template_role_id(&app, "administrator").await;
    let resp = app
        .post_json(
            &format!("/api/v1/users/{user_id}/roles"),
            &json!({ "role_id": template_id }),
        )
        .await;
    assert_eq!(resp.status(), 409);
}

#[tokio::test]
async fn create_user_with_template_role_returns_409() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let org_uuid = Uuid::parse_str(&org).unwrap();
    let template_id = testkit::template_role_id(&app, "administrator").await;

    let resp = app
        .post_json(
            "/api/v1/users",
            &json!({
                "username": "newuser",
                "first_name": "New",
                "last_name": "User",
                "email": "newuser@example.com",
                "organization_id": org_uuid,
                "role_ids": [template_id]
            }),
        )
        .await;
    assert_eq!(resp.status(), 409);
}

#[tokio::test]
async fn set_organization_persists() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let user_id = Uuid::new_v4();

    let resp = app
        .patch_json(
            &format!("/api/v1/users/{user_id}/organization"),
            &json!({ "organization_id": org }),
        )
        .await;
    assert_eq!(resp.status(), 200);

    let stored = sqlx::query_scalar!(
        r#"SELECT organization_id FROM user_profiles WHERE id = $1"#,
        user_id
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(stored, Uuid::parse_str(&org).unwrap());
}

#[tokio::test]
async fn list_users_filtered_by_role_uses_db_assignments() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let org_uuid = Uuid::parse_str(&org).unwrap();
    let role_id = Uuid::parse_str(&create_role(&app, &org, "Gießtrupp").await).unwrap();
    let user_id = Uuid::new_v4();

    sqlx::query!(
        r#"INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)"#,
        user_id,
        org_uuid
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

    let resp = app.get(&format!("/api/v1/users?role_id={role_id}")).await;
    assert_eq!(resp.status(), 200);
    // In demo mode the Keycloak path resolves no identities, so the DB-derived
    // id set yields an empty page (deterministic).
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(body["data"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn list_users_accepts_include_descendants() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;

    let resp = app
        .get(&format!(
            "/api/v1/users?organization_id={org}&include_descendants=true"
        ))
        .await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(body["data"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn list_users_search_matches_the_demo_user() {
    let app = spawn_app().await;

    let resp = app.get("/api/v1/users?query=tester").await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"][0]["username"], "ttester");
}

#[tokio::test]
async fn list_users_search_without_hits_returns_an_empty_page() {
    let app = spawn_app().await;

    let resp = app.get("/api/v1/users?query=zzzznobody").await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(body["data"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn list_users_empty_string_search_behaves_like_no_search() {
    let app = spawn_app().await;

    // A cleared search field arrives as an empty string.
    let resp = app.get("/api/v1/users?query=").await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn list_users_whitespace_search_is_trimmed() {
    let app = spawn_app().await;

    // Whitespace-only must not filter either.
    let resp = app.get("/api/v1/users?query=%20%20").await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
}

const SELF_ID: &str = "00000000-0000-0000-0000-000000000000";

#[tokio::test]
async fn assigning_a_role_to_yourself_returns_409() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let org_uuid = Uuid::parse_str(&org).unwrap();
    let role_id = create_role(&app, &org, "Gießtrupp").await;
    let self_uuid = Uuid::nil();

    // PATCH .../organization is itself blocked by the self-lock guard, so the
    // profile row is seeded directly, in the role's own organization — that
    // makes the org-match check pass, so the self-lock guard is what actually
    // fires and the 409 below is not a false positive from another guard.
    sqlx::query!(
        r#"INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)"#,
        self_uuid,
        org_uuid
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    let resp = app
        .post_json(
            &format!("/api/v1/users/{SELF_ID}/roles"),
            &json!({ "role_id": role_id }),
        )
        .await;

    assert_eq!(resp.status(), 409);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"],
        "a user cannot change their own roles or organization"
    );

    // Side-effect assertion: role must not have been assigned.
    let assigned_roles: Vec<Uuid> = sqlx::query_scalar!(
        r#"SELECT role_id FROM role_assignments WHERE user_id = $1"#,
        self_uuid
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    let role_uuid = Uuid::parse_str(&role_id).unwrap();
    assert!(!assigned_roles.contains(&role_uuid));
}

#[tokio::test]
async fn revoking_a_role_from_yourself_returns_409() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let org_uuid = Uuid::parse_str(&org).unwrap();
    let role_id = create_role(&app, &org, "Gießtrupp").await;
    let role_uuid = Uuid::parse_str(&role_id).unwrap();
    let self_uuid = Uuid::nil();

    // Seed a real assignment so the 409 has something to leave alone.
    // role_assignments.user_id references user_profiles(id), so the profile
    // row must exist first.
    sqlx::query!(
        r#"INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)"#,
        self_uuid,
        org_uuid
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO role_assignments (user_id, role_id) VALUES ($1, $2)"#,
        self_uuid,
        role_uuid
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    let resp = app
        .delete(&format!("/api/v1/users/{SELF_ID}/roles/{role_id}"))
        .await;

    assert_eq!(resp.status(), 409);

    // Side-effect assertion: the seeded assignment must still be there.
    let assigned_roles: Vec<Uuid> = sqlx::query_scalar!(
        r#"SELECT role_id FROM role_assignments WHERE user_id = $1"#,
        self_uuid
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert!(assigned_roles.contains(&role_uuid));
}

#[tokio::test]
async fn moving_yourself_to_another_organization_returns_409() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;

    let resp = app
        .patch_json(
            &format!("/api/v1/users/{SELF_ID}/organization"),
            &json!({ "organization_id": org }),
        )
        .await;

    assert_eq!(resp.status(), 409);

    // Side-effect assertion: organization assignment must not have succeeded.
    let self_uuid = Uuid::nil();
    let target_org = Uuid::parse_str(&org).unwrap();
    let count: Option<i64> = sqlx::query_scalar!(
        r#"SELECT COUNT(*) FROM user_profiles WHERE id = $1 AND organization_id = $2"#,
        self_uuid,
        target_org
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(
        count,
        Some(0),
        "user should not be assigned to target organization"
    );
}

#[tokio::test]
async fn updating_your_own_profile_stays_allowed() {
    let app = spawn_app().await;

    // Only the access path is locked; availability and licenses stay editable.
    let resp = app
        .put_json(&format!("/api/v1/users/{SELF_ID}"), &valid_body())
        .await;

    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn update_user_rejects_the_former_field_name() {
    let app = spawn_app().await;
    let mut body = valid_body();
    let fields = body.as_object_mut().unwrap();
    fields.remove("plan_selectable");
    // The core field's name before the rename.
    fields.insert("watering_plan_selectable".into(), serde_json::json!(false));

    let resp = app
        .put_json(&format!("/api/v1/users/{SELF_ID}"), &body)
        .await;

    // A silently defaulted flag would make the person selectable again.
    assert_eq!(resp.status(), 422);
}

#[tokio::test]
async fn user_response_carries_plan_selectable() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/users/me").await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["plan_selectable"], true);
}

const CALLER_PERMISSIONS: &[&str] = &["user:create", "role:read", "sensor:read"];

fn new_person(org: Uuid, role_ids: &[Uuid]) -> serde_json::Value {
    json!({
        "username": "mmustermann",
        "first_name": "Max",
        "last_name": "Mustermann",
        "email": "max@example.com",
        "organization_id": org,
        "role_ids": role_ids,
    })
}

async fn seed_role(app: &testkit::TestApp, org: Uuid, permissions: &[&str]) -> Uuid {
    let permissions: Vec<String> = permissions.iter().map(|p| p.to_string()).collect();
    sqlx::query_scalar!(
        r#"INSERT INTO roles (id, organization_id, name, permissions)
           VALUES (gen_random_uuid(), $1, 'Planung', $2)
           RETURNING id"#,
        org,
        &permissions,
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap()
}

fn has_initial_password_shape(password: &str) -> bool {
    let groups: Vec<&str> = password.split('-').collect();
    let plain: String = groups.concat();
    groups.len() == 4
        && groups.iter().all(|g| g.len() == 5)
        && plain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() && !"0O1lI".contains(c))
        && plain.chars().any(|c| c.is_ascii_uppercase())
        && plain.chars().any(|c| c.is_ascii_lowercase())
        && plain.chars().any(|c| c.is_ascii_digit())
}

#[tokio::test]
async fn creating_a_user_returns_the_person_and_an_initial_password() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Mandant", CALLER_PERMISSIONS).await;
    let role = seed_role(&app, org, &["sensor:read"]).await;
    let new_id = Uuid::now_v7();
    harness.mock_account_creation(new_id, "mmustermann").await;

    let resp = app
        .post_json_with_bearer("/api/v1/users", &new_person(org, &[role]), &token)
        .await;

    assert_eq!(resp.status(), 201);
    assert_eq!(
        resp.headers()
            .get("cache-control")
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["user"]["username"], "mmustermann");
    assert_eq!(body["user"]["id"], new_id.to_string());
    assert!(has_initial_password_shape(
        body["initial_password"].as_str().unwrap()
    ));
    let stored_org: Uuid = sqlx::query_scalar!(
        r#"SELECT organization_id FROM user_profiles WHERE id = $1"#,
        new_id
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(stored_org, org);
    let assigned: Vec<Uuid> = sqlx::query_scalar!(
        r#"SELECT role_id FROM role_assignments WHERE user_id = $1"#,
        new_id
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(assigned, vec![role]);
}

#[tokio::test]
async fn the_initial_password_is_sent_to_the_identity_provider_as_temporary() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Mandant", CALLER_PERMISSIONS).await;
    let new_id = Uuid::now_v7();
    harness.mock_account_creation(new_id, "mmustermann").await;

    let resp = app
        .post_json_with_bearer("/api/v1/users", &new_person(org, &[]), &token)
        .await;

    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    let sent = harness
        .password_set_for(new_id)
        .await
        .expect("password set");
    assert_eq!(sent["temporary"], true);
    assert_eq!(sent["value"], body["initial_password"]);
}

#[tokio::test]
async fn creating_a_user_with_a_role_of_another_organization_returns_422() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Mandant", CALLER_PERMISSIONS).await;
    // A sub-unit stays within the caller's grants, so the role check, not the
    // permission check, is what refuses the request.
    let sub_unit: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO organizations (id, parent_id, name) VALUES (gen_random_uuid(), $1, 'Unterbereich') RETURNING id"#,
        org
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    let foreign_role = seed_role(&app, sub_unit, &["sensor:read"]).await;
    harness
        .mock_account_creation(Uuid::now_v7(), "mmustermann")
        .await;

    let resp = app
        .post_json_with_bearer("/api/v1/users", &new_person(org, &[foreign_role]), &token)
        .await;

    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "organization_mismatch.role_vs_user");
    assert!(harness.account_creations().await.is_empty());
}

#[tokio::test]
async fn creating_a_user_with_a_role_beyond_the_callers_grants_returns_403() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Mandant", CALLER_PERMISSIONS).await;
    let stronger_role = seed_role(&app, org, &["sensor:read", "sensor:delete"]).await;
    harness
        .mock_account_creation(Uuid::now_v7(), "mmustermann")
        .await;

    let resp = app
        .post_json_with_bearer("/api/v1/users", &new_person(org, &[stronger_role]), &token)
        .await;

    assert_eq!(resp.status(), 403);
    assert!(harness.account_creations().await.is_empty());
}

#[tokio::test]
async fn creating_a_user_with_a_taken_username_returns_409() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Mandant", CALLER_PERMISSIONS).await;
    harness.mock_account_conflict().await;

    let resp = app
        .post_json_with_bearer("/api/v1/users", &new_person(org, &[]), &token)
        .await;

    assert_eq!(resp.status(), 409);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "user.identity_taken");
}

#[tokio::test]
async fn creating_a_user_without_a_first_name_returns_400() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) =
        seed_user_with_permissions(&harness, &app, "Mandant", CALLER_PERMISSIONS).await;
    harness
        .mock_account_creation(Uuid::now_v7(), "mmustermann")
        .await;
    let mut body = new_person(org, &[]);
    body["first_name"] = json!("  ");

    let resp = app
        .post_json_with_bearer("/api/v1/users", &body, &token)
        .await;

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "request.validation_failed");
    assert!(harness.account_creations().await.is_empty());
}

#[tokio::test]
async fn creating_a_user_needs_user_create() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token) = seed_user_with_permissions(&harness, &app, "Mandant", &["user:read"]).await;
    harness
        .mock_account_creation(Uuid::now_v7(), "mmustermann")
        .await;

    let resp = app
        .post_json_with_bearer("/api/v1/users", &new_person(org, &[]), &token)
        .await;

    assert_eq!(resp.status(), 403);
    assert!(harness.account_creations().await.is_empty());
}

#[tokio::test]
async fn creating_a_user_in_the_demo_bypass_answers_without_an_identity_provider() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;

    let resp = app
        .post_json(
            "/api/v1/users",
            &new_person(Uuid::parse_str(&org).unwrap(), &[]),
        )
        .await;

    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["user"]["username"], "mmustermann");
    assert!(has_initial_password_shape(
        body["initial_password"].as_str().unwrap()
    ));
}
