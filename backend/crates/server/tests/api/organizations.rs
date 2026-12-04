use domain::{
    authorization::{Action, Permission, ResourceKey},
    module::ModuleKey,
    role::{CoreTemplate, RoleTemplateCatalog, RoleTemplateDeclaration},
};
use server::{
    infra::pg_role_templates::PgRoleTemplates, service::role_templates::core_declaration,
};
use uuid::Uuid;

use crate::helpers::spawn_app;
use testkit::{ROOT_ORG_ID, TestApp};

async fn create_org(app: &TestApp, name: &str) -> String {
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": name, "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    created["id"].as_str().unwrap().to_owned()
}

async fn seed_profile_in(app: &TestApp, org_id: &str) -> Uuid {
    let user_id = Uuid::new_v4();
    sqlx::query("INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(Uuid::parse_str(org_id).unwrap())
        .execute(&app.db_pool)
        .await
        .unwrap();
    user_id
}

#[tokio::test]
async fn create_organization_copies_every_template() {
    let app = spawn_app().await;
    let resp = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "TBZ Flensburg", "parent_id": ROOT_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 201);
    let org: serde_json::Value = resp.json().await.unwrap();
    let org_id = org["id"].as_str().unwrap();

    let roles: serde_json::Value = app
        .get(&format!("/api/v1/organizations/{org_id}/roles"))
        .await
        .json()
        .await
        .unwrap();
    let names: Vec<&str> = roles
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        roles.as_array().unwrap().len(),
        testkit::template_count(&app).await
    );
    assert!(names.contains(&"Administrator"));
}

#[tokio::test]
async fn a_new_organization_gets_keyed_copies_of_declared_templates() {
    let app = spawn_app().await;
    let org_id = create_org(&app, "TBZ Flensburg").await;

    let roles: Vec<serde_json::Value> = app
        .get(&format!("/api/v1/organizations/{org_id}/roles"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(roles.len(), testkit::template_count(&app).await);
    for role in &roles {
        let key = role["template_key"].as_str().unwrap_or_default();
        assert!(
            CoreTemplate::ALL.contains(&key),
            "{} carries no declared key: {key:?}",
            role["name"]
        );
    }

    let thing = ResourceKey::declare("thing");
    let extended = RoleTemplateCatalog::new(
        core_declaration(),
        [(
            ModuleKey::new("alpha").unwrap(),
            vec![thing],
            RoleTemplateDeclaration::new().extend(
                CoreTemplate::OBSERVER,
                [Permission::new(thing, Action::Read)],
            ),
        )],
    )
    .unwrap();
    PgRoleTemplates::new(app.db_pool.clone())
        .reconcile(&extended)
        .await
        .unwrap();

    let observer: Vec<String> = sqlx::query_scalar(
        "SELECT permissions FROM roles WHERE organization_id = $1 AND template_key = $2",
    )
    .bind(Uuid::parse_str(&org_id).unwrap())
    .bind(CoreTemplate::OBSERVER)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert!(
        observer.iter().any(|p| p == "thing:read"),
        "the copy was not extended: {observer:?}"
    );
}

#[tokio::test]
async fn sibling_name_conflict_returns_409() {
    let app = spawn_app().await;
    let body = serde_json::json!({ "name": "TBZ", "parent_id": ROOT_ORG_ID });
    assert_eq!(
        app.post_json("/api/v1/organizations", &body).await.status(),
        201
    );
    assert_eq!(
        app.post_json("/api/v1/organizations", &body).await.status(),
        409
    );
}

#[tokio::test]
async fn list_contains_seeded_root() {
    let app = spawn_app().await;
    let resp = app.get("/api/v1/organizations").await;
    assert_eq!(resp.status(), 200);
    let orgs: serde_json::Value = resp.json().await.unwrap();
    assert!(
        orgs.as_array()
            .unwrap()
            .iter()
            .any(|o| o["id"] == ROOT_ORG_ID.to_string() && o["parent_id"].is_null())
    );
}

#[tokio::test]
async fn rename_updates_the_name() {
    let app = spawn_app().await;
    let org: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "Alt", "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    let id = org["id"].as_str().unwrap();
    let resp = app
        .put_json(
            &format!("/api/v1/organizations/{id}"),
            &serde_json::json!({ "name": "Neu" }),
        )
        .await;
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["name"],
        "Neu"
    );
}

#[tokio::test]
async fn delete_with_children_returns_409_and_root_is_immutable() {
    let app = spawn_app().await;
    let parent: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "P", "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    let pid = parent["id"].as_str().unwrap();
    app.post_json(
        "/api/v1/organizations",
        &serde_json::json!({ "name": "C", "parent_id": pid }),
    )
    .await;

    assert_eq!(
        app.delete(&format!("/api/v1/organizations/{pid}"))
            .await
            .status(),
        409
    );
    assert_eq!(
        app.delete(&format!("/api/v1/organizations/{ROOT_ORG_ID}"))
            .await
            .status(),
        409
    );
}

#[tokio::test]
async fn delete_empty_org_succeeds() {
    let app = spawn_app().await;
    let org: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "Weg", "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    let id = org["id"].as_str().unwrap();
    assert_eq!(
        app.delete(&format!("/api/v1/organizations/{id}"))
            .await
            .status(),
        204
    );
}

#[tokio::test]
async fn update_sets_address_and_returns_it() {
    let app = spawn_app().await;
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "Stadtgärtnerei Nord", "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    let org_id = created["id"].as_str().unwrap().to_owned();

    let resp = app
        .put_json(
            &format!("/api/v1/organizations/{org_id}"),
            &serde_json::json!({
                "name": "Stadtgärtnerei Nord",
                "address": {
                    "street": "Nordergraben 12",
                    "postal_code": "24937",
                    "city": "Flensburg"
                },
                "contact_person_id": null
            }),
        )
        .await;
    assert_eq!(resp.status(), 200);

    let detail: serde_json::Value = app
        .get(&format!("/api/v1/organizations/{org_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(detail["address"]["postal_code"], "24937");
    assert_eq!(detail["address"]["city"], "Flensburg");
    assert!(detail["contact_person"].is_null());
}

#[tokio::test]
async fn update_clears_the_address_when_omitted() {
    let app = spawn_app().await;
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "Bauhof Mürwik", "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    let org_id = created["id"].as_str().unwrap().to_owned();
    let path = format!("/api/v1/organizations/{org_id}");

    app.put_json(
        &path,
        &serde_json::json!({
            "name": "Bauhof Mürwik",
            "address": { "street": "Am Hafen 3", "postal_code": "24944", "city": "Flensburg" }
        }),
    )
    .await;

    let resp = app
        .put_json(&path, &serde_json::json!({ "name": "Bauhof Mürwik" }))
        .await;
    assert_eq!(resp.status(), 200);

    let detail: serde_json::Value = app.get(&path).await.json().await.unwrap();
    assert!(detail["address"].is_null());
}

#[tokio::test]
async fn update_rejects_a_partial_address() {
    let app = spawn_app().await;
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "Team Duburg", "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    let org_id = created["id"].as_str().unwrap();

    let resp = app
        .put_json(
            &format!("/api/v1/organizations/{org_id}"),
            &serde_json::json!({
                "name": "Team Duburg",
                "address": { "street": "Am Hafen 3", "postal_code": "", "city": "Flensburg" }
            }),
        )
        .await;
    assert_eq!(resp.status(), 400);
}

#[tokio::test]
async fn update_rejects_a_contact_person_from_outside_the_organization() {
    let app = spawn_app().await;
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "Team Jürgensby", "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    let org_id = created["id"].as_str().unwrap();

    let resp = app
        .put_json(
            &format!("/api/v1/organizations/{org_id}"),
            &serde_json::json!({
                "name": "Team Jürgensby",
                "contact_person_id": "01980000-0000-7000-8000-0000000000ff"
            }),
        )
        .await;
    assert_eq!(resp.status(), 422);
}

#[tokio::test]
async fn update_rejects_the_root() {
    let app = spawn_app().await;
    let resp = app
        .put_json(
            &format!("/api/v1/organizations/{ROOT_ORG_ID}"),
            &serde_json::json!({ "name": "Anders" }),
        )
        .await;
    assert_eq!(resp.status(), 409);
}

#[tokio::test]
async fn list_reports_member_counts() {
    let app = spawn_app().await;
    let org_id = create_org(&app, "Zählwerk").await;
    seed_profile_in(&app, &org_id).await;
    seed_profile_in(&app, &org_id).await;

    let orgs: serde_json::Value = app.get("/api/v1/organizations").await.json().await.unwrap();
    let org = orgs
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["id"] == org_id.as_str())
        .unwrap();
    assert_eq!(org["member_count"], 2);
}

/// The stored id must survive a round trip so a client cannot baseline from an
/// unresolved `contact_person` and clear the reference on the next save. Only
/// the update response is asserted here: reading the detail back would resolve
/// the person against Keycloak, which the test harness does not run.
#[tokio::test]
async fn update_returns_the_raw_contact_person_id() {
    let app = spawn_app().await;
    let org_id = create_org(&app, "Kontaktstelle").await;
    let member = seed_profile_in(&app, &org_id).await;

    let resp = app
        .put_json(
            &format!("/api/v1/organizations/{org_id}"),
            &serde_json::json!({ "name": "Kontaktstelle", "contact_person_id": member }),
        )
        .await;
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["contact_person_id"],
        member.to_string()
    );
}

/// A contact person who changes organization must not stay referenced: the FK
/// on `contact_person_id` only fires when the profile is deleted, not when its
/// membership moves.
#[tokio::test]
async fn moving_the_contact_person_away_clears_the_reference() {
    let app = spawn_app().await;
    let org_id = create_org(&app, "Kontaktstelle").await;
    let elsewhere = create_org(&app, "Betriebshof Sued").await;
    let member = seed_profile_in(&app, &org_id).await;
    app.put_json(
        &format!("/api/v1/organizations/{org_id}"),
        &serde_json::json!({ "name": "Kontaktstelle", "contact_person_id": member }),
    )
    .await;

    let resp = app
        .patch_json(
            &format!("/api/v1/users/{member}/organization"),
            &serde_json::json!({ "organization_id": elsewhere }),
        )
        .await;
    assert_eq!(resp.status(), 200);

    let stored: Option<Uuid> =
        sqlx::query_scalar("SELECT contact_person_id FROM organizations WHERE id = $1")
            .bind(Uuid::parse_str(&org_id).unwrap())
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(stored, None);
}

/// The uuid-that-does-not-exist case only proves that no membership row was
/// found; this one proves `ensure_member` compares organizations.
#[tokio::test]
async fn update_rejects_a_contact_person_from_another_organization() {
    let app = spawn_app().await;
    let target = create_org(&app, "Team Fruerlund").await;
    let other = create_org(&app, "Team Engelsby").await;
    let outsider = seed_profile_in(&app, &other).await;

    let resp = app
        .put_json(
            &format!("/api/v1/organizations/{target}"),
            &serde_json::json!({ "name": "Team Fruerlund", "contact_person_id": outsider }),
        )
        .await;
    assert_eq!(resp.status(), 422);
}

async fn visible_org_ids(app: &TestApp, token: &str) -> Vec<String> {
    let orgs: serde_json::Value = reqwest::Client::new()
        .get(format!("{}/api/v1/organizations", app.address))
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    orgs.as_array()
        .unwrap()
        .iter()
        .map(|o| o["id"].as_str().unwrap().to_owned())
        .collect()
}

/// Each tenant admin may read organizations, but only inside their own subtree —
/// the flat list must not leak sibling tenants' addresses and contact people.
#[tokio::test]
async fn list_organizations_is_scoped_to_the_callers_subtree() {
    use crate::helpers::spawn_with_auth;
    use testkit::seed_user_with_permissions;

    let (harness, app) = spawn_with_auth().await;
    let (org_a, token_a) =
        seed_user_with_permissions(&harness, &app, "Tenant A", &["organization:read"]).await;
    let (org_b, token_b) =
        seed_user_with_permissions(&harness, &app, "Tenant B", &["organization:read"]).await;

    assert_eq!(
        visible_org_ids(&app, &token_a).await,
        vec![org_a.to_string()]
    );
    assert_eq!(
        visible_org_ids(&app, &token_b).await,
        vec![org_b.to_string()]
    );
}

#[tokio::test]
async fn listing_organizations_without_read_permission_is_forbidden() {
    use crate::helpers::spawn_with_auth;
    use testkit::seed_user_with_permissions;

    let (harness, app) = spawn_with_auth().await;
    let (_org, token) =
        seed_user_with_permissions(&harness, &app, "No Org Read", &["test_module_thing:read"])
            .await;

    let status = reqwest::Client::new()
        .get(format!("{}/api/v1/organizations", app.address))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status, 403);
}
