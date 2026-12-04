use serde_json::json;
use uuid::Uuid;

use crate::helpers::{spawn_app, test_module_catalog};
use testkit::ROOT_ORG_ID;

/// Seeds an org under root, a role carrying `permissions`, and a user in
/// that org holding it. Returns (org_id, role_id, token).
async fn seed_user_holding(
    harness: &testkit::auth::AuthHarness,
    app: &testkit::TestApp,
    org_name: &str,
    permissions: &[&str],
) -> (Uuid, Uuid, String) {
    let org_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO organizations (id, parent_id, name) VALUES (gen_random_uuid(), $1::uuid, $2) RETURNING id"#,
        ROOT_ORG_ID,
        org_name
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    let role_id = insert_role(app, org_id, "Org-Admin", permissions).await;
    let user_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)"#,
        user_id,
        org_id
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
    let token = harness.sign_token(json!({ "sub": user_id.to_string() }));
    (org_id, role_id, token)
}

async fn insert_role(
    app: &testkit::TestApp,
    org_id: Uuid,
    name: &str,
    permissions: &[&str],
) -> Uuid {
    let permissions: Vec<String> = permissions.iter().map(|p| (*p).to_string()).collect();
    // Indentation inside the literal is load-bearing: sqlx keys its offline
    // cache on the exact query text, so reflowing this churns `.sqlx/`.
    sqlx::query_scalar!(
        r#"INSERT INTO roles (id, organization_id, name, permissions)
               VALUES (gen_random_uuid(), $1, $2, $3) RETURNING id"#,
        org_id,
        name,
        &permissions
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap()
}

async fn create_org(app: &testkit::TestApp, name: &str) -> String {
    let resp = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": name, "parent_id": ROOT_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 201);
    resp.json::<serde_json::Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn templates_endpoint_lists_the_declared_templates() {
    let app = spawn_app().await;
    let templates: serde_json::Value = app
        .get("/api/v1/roles/templates")
        .await
        .json()
        .await
        .unwrap();
    let mut keys: Vec<&str> = templates
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["template_key"].as_str().unwrap())
        .collect();
    keys.sort_unstable();
    let mut declared = domain::role::CoreTemplate::ALL;
    declared.sort_unstable();
    assert_eq!(
        keys, declared,
        "stored templates no module declares are hidden"
    );
    assert!(
        templates
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["is_template"] == true)
    );
}

#[tokio::test]
async fn permissions_endpoint_lists_the_catalog() {
    let app = spawn_app().await;
    let perms: serde_json::Value = app.get("/api/v1/permissions").await.json().await.unwrap();
    let expected: Vec<String> = test_module_catalog()
        .permissions()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(perms, serde_json::json!(expected));
    assert!(
        perms
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("test_module_thing:read"))
    );
}

#[tokio::test]
async fn create_role_from_scratch_and_duplicate_name_conflicts() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let body = serde_json::json!({ "name": "Sammeltrupp", "permissions": ["test_module_thing:read", "test_module_thing:update"] });
    let resp = app
        .post_json(&format!("/api/v1/organizations/{org}/roles"), &body)
        .await;
    assert_eq!(resp.status(), 201);
    assert_eq!(
        app.post_json(&format!("/api/v1/organizations/{org}/roles"), &body)
            .await
            .status(),
        409
    );
}

#[tokio::test]
async fn create_role_rejects_unknown_permission() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let body = serde_json::json!({ "name": "Kaputt", "permissions": ["garden:fly"] });
    assert_eq!(
        app.post_json(&format!("/api/v1/organizations/{org}/roles"), &body)
            .await
            .status(),
        400
    );
}

#[tokio::test]
async fn copy_role_binds_copy_to_target_org() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let templates: serde_json::Value = app
        .get("/api/v1/roles/templates")
        .await
        .json()
        .await
        .unwrap();
    let template_id = templates.as_array().unwrap()[0]["id"].as_str().unwrap();
    // Kopie unter neuem Namen nötig, weil die Template-Kopien beim Org-Anlegen
    // die Originalnamen bereits belegen.
    let resp = app
        .post_json(
            &format!("/api/v1/organizations/{org}/roles"),
            &serde_json::json!({ "copy_from_role_id": template_id, "name": "Admin Kopie" }),
        )
        .await;
    assert_eq!(resp.status(), 201);
    let role: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(role["organization_id"], org.as_str());
    assert_eq!(role["is_template"], false);
}

#[tokio::test]
async fn update_and_delete_work_for_org_roles_but_not_templates() {
    let app = spawn_app().await;
    let org = create_org(&app, "TBZ").await;
    let role: serde_json::Value = app
        .post_json(
            &format!("/api/v1/organizations/{org}/roles"),
            &serde_json::json!({ "name": "Temp", "permissions": ["test_module_thing:read"] }),
        )
        .await
        .json()
        .await
        .unwrap();
    let role_id = role["id"].as_str().unwrap();

    let resp = app
        .patch_json(
            &format!("/api/v1/roles/{role_id}"),
            &serde_json::json!({ "name": "Umbenannt", "description": "Neu", "permissions": ["test_module_thing:read", "sensor:read"] }),
        )
        .await;
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["permissions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    assert_eq!(
        app.delete(&format!("/api/v1/roles/{role_id}"))
            .await
            .status(),
        204
    );

    let templates: serde_json::Value = app
        .get("/api/v1/roles/templates")
        .await
        .json()
        .await
        .unwrap();
    let template_id = templates.as_array().unwrap()[0]["id"].as_str().unwrap();
    assert_eq!(
        app.patch_json(
            &format!("/api/v1/roles/{template_id}"),
            &serde_json::json!({ "name": "X", "description": null, "permissions": [] })
        )
        .await
        .status(),
        409
    );
    assert_eq!(
        app.delete(&format!("/api/v1/roles/{template_id}"))
            .await
            .status(),
        409
    );
}

/// Real-auth harness for the self-lockout guard (OP#3133). The demo bypass
/// grants unrestricted access, so these cases only exist with `auth.enabled`.
mod self_lockout {
    use super::{insert_role, seed_user_holding};
    use crate::helpers::spawn_with_auth;
    use serde_json::json;
    use uuid::Uuid;

    async fn permissions_of(app: &testkit::TestApp, role_id: Uuid) -> Vec<String> {
        sqlx::query_scalar!(r#"SELECT permissions FROM roles WHERE id = $1"#, role_id)
            .fetch_one(&app.db_pool)
            .await
            .unwrap()
    }

    async fn patch_role(
        app: &testkit::TestApp,
        token: &str,
        role_id: Uuid,
        name: &str,
        permissions: &[&str],
    ) -> reqwest::Response {
        reqwest::Client::new()
            .patch(format!("{}/api/v1/roles/{role_id}", app.address))
            .bearer_auth(token)
            .json(&json!({ "name": name, "description": null, "permissions": permissions }))
            .send()
            .await
            .unwrap()
    }

    const ADMIN: [&str; 4] = ["role:update", "role:delete", "user:update", "vehicle:read"];

    #[tokio::test]
    async fn emptying_your_own_administration_role_returns_409() {
        let (harness, app) = spawn_with_auth().await;
        let (_org, role_id, token) = seed_user_holding(&harness, &app, "TBZ", &ADMIN).await;

        let resp = patch_role(&app, &token, role_id, "Org-Admin", &["vehicle:read"]).await;

        assert_eq!(resp.status(), 409);
        let body: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(
            body["error"],
            "this change would remove your own right to administer roles and members"
        );

        // Side-effect assertion: the role must be untouched.
        let after = permissions_of(&app, role_id).await;
        assert!(after.contains(&"role:update".to_string()));
        assert!(after.contains(&"user:update".to_string()));
    }

    #[tokio::test]
    async fn deleting_your_own_administration_role_returns_409() {
        let (harness, app) = spawn_with_auth().await;
        let (_org, role_id, token) = seed_user_holding(&harness, &app, "TBZ", &ADMIN).await;

        let resp = reqwest::Client::new()
            .delete(format!("{}/api/v1/roles/{role_id}", app.address))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();

        assert_eq!(resp.status(), 409);

        // Side-effect assertion: the role must still exist.
        let still_there: Option<i64> =
            sqlx::query_scalar!(r#"SELECT COUNT(*) FROM roles WHERE id = $1"#, role_id)
                .fetch_one(&app.db_pool)
                .await
                .unwrap();
        assert_eq!(still_there, Some(1));
    }

    #[tokio::test]
    async fn maintaining_your_own_role_stays_allowed() {
        let (harness, app) = spawn_with_auth().await;
        let (_org, role_id, token) = seed_user_holding(&harness, &app, "TBZ", &ADMIN).await;

        // Renamed and stripped of an unrelated permission, but still
        // administering: the guard must not block this.
        let resp = patch_role(
            &app,
            &token,
            role_id,
            "Verwaltung Nord",
            &["role:update", "user:update"],
        )
        .await;

        assert_eq!(resp.status(), 200);
        assert_eq!(permissions_of(&app, role_id).await.len(), 2);
    }

    #[tokio::test]
    async fn editing_a_role_you_do_not_hold_stays_allowed() {
        let (harness, app) = spawn_with_auth().await;
        let (org, _own_role, token) = seed_user_holding(&harness, &app, "TBZ", &ADMIN).await;
        let other = insert_role(&app, org, "Sammeltrupp", &["vehicle:read"]).await;

        let resp = patch_role(&app, &token, other, "Sammeltrupp", &[]).await;

        assert_eq!(resp.status(), 200);
        assert!(permissions_of(&app, other).await.is_empty());
    }

    #[tokio::test]
    async fn missing_role_update_still_returns_403_not_409() {
        let (harness, app) = spawn_with_auth().await;
        // No role:update at all, so the authorization check must fire before
        // the self-lockout guard ever runs.
        let (_org, role_id, token) =
            seed_user_holding(&harness, &app, "TBZ", &["role:read", "user:update"]).await;

        let resp = patch_role(&app, &token, role_id, "Org-Admin", &[]).await;

        assert_eq!(resp.status(), 403);
    }
}

/// Role names and permission sets describe how an organization is run.
/// Reading them across tenants was possible until OP#1110 because both
/// handlers took the caller without ever consulting it.
mod cross_org_reads {
    use super::{insert_role, seed_user_holding};
    use crate::helpers::spawn_with_auth;

    const READER: [&str; 1] = ["role:read"];

    async fn get(app: &testkit::TestApp, token: &str, path: &str) -> reqwest::Response {
        reqwest::Client::new()
            .get(format!("{}{path}", app.address))
            .bearer_auth(token)
            .send()
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn reading_a_role_of_another_organization_returns_404() {
        let (harness, app) = spawn_with_auth().await;
        let (_org_a, _role_a, token) = seed_user_holding(&harness, &app, "TBZ", &READER).await;
        let (org_b, _role_b, _other) =
            seed_user_holding(&harness, &app, "Stadtwerke", &READER).await;
        let foreign_role = insert_role(&app, org_b, "Sammeltrupp", &["vehicle:read"]).await;

        let resp = get(&app, &token, &format!("/api/v1/roles/{foreign_role}")).await;

        assert_eq!(
            resp.status().as_u16(),
            404,
            "an invisible role must read as absent, not as forbidden"
        );
    }

    #[tokio::test]
    async fn listing_roles_of_another_organization_returns_403() {
        let (harness, app) = spawn_with_auth().await;
        let (_org_a, _role_a, token) = seed_user_holding(&harness, &app, "TBZ", &READER).await;
        let (org_b, _role_b, _other) =
            seed_user_holding(&harness, &app, "Stadtwerke", &READER).await;

        let resp = get(
            &app,
            &token,
            &format!("/api/v1/organizations/{org_b}/roles"),
        )
        .await;

        assert_eq!(resp.status().as_u16(), 403);
    }

    #[tokio::test]
    async fn reading_a_role_in_your_own_organization_stays_allowed() {
        let (harness, app) = spawn_with_auth().await;
        let (_org, role_id, token) = seed_user_holding(&harness, &app, "TBZ", &READER).await;

        let resp = get(&app, &token, &format!("/api/v1/roles/{role_id}")).await;

        assert_eq!(resp.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn listing_roles_of_your_own_organization_stays_allowed() {
        let (harness, app) = spawn_with_auth().await;
        let (org, _role_id, token) = seed_user_holding(&harness, &app, "TBZ", &READER).await;

        let resp = get(&app, &token, &format!("/api/v1/organizations/{org}/roles")).await;

        assert_eq!(resp.status().as_u16(), 200);
    }

    /// Templates own no organization, so an org-scoped check would reject
    /// every one of them and break the copy-on-create flow.
    #[tokio::test]
    async fn a_template_stays_readable_by_id() {
        let (harness, app) = spawn_with_auth().await;
        let (_org, _role_id, token) = seed_user_holding(&harness, &app, "TBZ", &READER).await;
        let templates: serde_json::Value = get(&app, &token, "/api/v1/roles/templates")
            .await
            .json()
            .await
            .unwrap();
        let template_id = templates.as_array().unwrap()[0]["id"].as_str().unwrap();

        let resp = get(&app, &token, &format!("/api/v1/roles/{template_id}")).await;

        assert_eq!(resp.status().as_u16(), 200);
    }
}

#[tokio::test]
async fn the_setting_permission_lands_only_on_the_matching_templates() {
    let app = spawn_app().await;

    let rows = sqlx::query!(
        r#"SELECT template_key AS "template_key!", permissions FROM roles
           WHERE organization_id IS NULL AND template_key IS NOT NULL"#
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();

    for row in rows {
        let has_read = row.permissions.iter().any(|p| p == "setting:read");
        let has_update = row.permissions.iter().any(|p| p == "setting:update");
        match row.template_key.as_str() {
            "administrator" => assert!(has_read && has_update),
            "observer" => assert!(has_read && !has_update),
            _ => assert!(!has_read && !has_update),
        }
    }
}

#[tokio::test]
async fn a_hand_edited_role_is_left_alone_by_the_setting_migration() {
    let app = spawn_app().await;
    let id = uuid::Uuid::now_v7();
    let root = testkit::ROOT_ORG_ID;
    sqlx::query(
        "INSERT INTO roles (id, organization_id, name, permissions, template_key)
         VALUES ($1, $2, 'Handgemacht', ARRAY['vehicle:read'], NULL)",
    )
    .bind(id)
    .bind(root)
    .execute(&app.db_pool)
    .await
    .unwrap();

    let permissions = sqlx::query_scalar!(r#"SELECT permissions FROM roles WHERE id = $1"#, id)
        .fetch_one(&app.db_pool)
        .await
        .unwrap();

    assert_eq!(permissions, vec!["vehicle:read".to_string()]);
}

// The settings section sits on the organization page, which loads the whole
// tree: `setting:read` without `organization:read` reaches nothing at all.
#[tokio::test]
async fn the_observer_template_can_reach_the_organization_settings() {
    let app = spawn_app().await;

    let permissions = sqlx::query_scalar!(
        r#"SELECT permissions AS "permissions!" FROM roles
           WHERE organization_id IS NULL AND template_key = 'observer'"#
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();

    assert!(permissions.iter().any(|p| p == "setting:read"));
    assert!(permissions.iter().any(|p| p == "organization:read"));
}
