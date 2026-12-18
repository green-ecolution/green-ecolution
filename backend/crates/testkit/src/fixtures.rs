use secrecy::SecretString;
use serde_json::json;
use server::configuration::AuthSettings;
use uuid::Uuid;

use crate::{TestApp, auth::AuthHarness};

/// The organization tree's root, seeded by the core migrations.
pub const ROOT_ORG_ID: Uuid = Uuid::from_u128(0x0198_0000_0000_7000_8000_0000_0000_0001);

// `issuer_url` must still match `/realms/<name>` even when `enabled = false`
// — `KeycloakClient::new` parses it at boot regardless.
pub fn disabled_auth_settings() -> AuthSettings {
    AuthSettings {
        enabled: false,
        issuer_url: "http://127.0.0.1:1/realms/test".to_string(),
        frontend_client_id: "frontend".to_string(),
        backend_client_id: "backend".to_string(),
        backend_client_secret: SecretString::from("test".to_string()),
        jwks_refresh_interval_secs: 60,
        jwks_refresh_timeout_secs: 5,
        default_redirect_url: "http://127.0.0.1/cb".to_string(),
        expected_audience: None,
    }
}

pub async fn set_module(app: &TestApp, holder: Uuid, key: &str, released: bool, enabled: bool) {
    sqlx::query(
        "INSERT INTO organization_modules (organization_id, module_key, released, enabled)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (organization_id, module_key)
         DO UPDATE SET released = EXCLUDED.released, enabled = EXCLUDED.enabled",
    )
    .bind(holder)
    .bind(key)
    .bind(released)
    .bind(enabled)
    .execute(&app.db_pool)
    .await
    .unwrap();
}

/// Template rows of modules this build does not register stay in the
/// database, so count what the API serves rather than the rows.
pub async fn template_count(app: &TestApp) -> usize {
    let templates: Vec<serde_json::Value> = app
        .get("/api/v1/roles/templates")
        .await
        .json()
        .await
        .expect("role templates must be a JSON list");
    templates.len()
}

/// Id of the stored role template with `key`.
pub async fn template_role_id(app: &TestApp, key: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM roles WHERE organization_id IS NULL AND template_key = $1")
        .bind(key)
        .fetch_one(&app.db_pool)
        .await
        .expect("template is reconciled at startup")
}

/// Installs an enabled plugin in the root org and returns its plaintext key.
pub async fn install_plugin(app: &TestApp, slug: &str, permissions: &[&str]) -> String {
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/plugins",
            &json!({
                "slug": slug,
                "name": slug,
                "organization_id": ROOT_ORG_ID,
                "permissions": permissions,
                "required_permissions": [],
                "frontend": { "mode": "none" }
            }),
        )
        .await
        .json()
        .await
        .expect("install failed");

    app.patch_json(
        &format!("/api/v1/plugins/{slug}"),
        &json!({ "enabled": true }),
    )
    .await;

    created["key"]
        .as_str()
        .expect("no key returned")
        .to_string()
}

/// Seeds the start points of the production seed file by name and place,
/// replenishing `station_kinds`, plus a "Depot Nord" the routing tests select
/// by name (lat≈54.81).
pub(crate) async fn seed_routing_depots(pool: &sqlx::PgPool, station_kinds: &[String]) {
    sqlx::query(
        r#"INSERT INTO depots (id, name, latitude, longitude, geometry, replenishes, is_default, organization_id) VALUES
           (gen_random_uuid(), 'Betriebshof Schleswiger Straße', 54.76879146396569, 9.434803531218018, ST_SetSRID(ST_MakePoint(9.434803531218018, 54.76879146396569), 4326), $2, TRUE, $1),
           (gen_random_uuid(), 'Klärwerk Kielseng', 54.80518123149477, 9.447145106541388, ST_SetSRID(ST_MakePoint(9.447145106541388, 54.80518123149477), 4326), $2, FALSE, $1),
           (gen_random_uuid(), 'Depot Nord', 54.81, 9.45, ST_SetSRID(ST_MakePoint(9.45, 54.81), 4326), '{}', FALSE, $1)"#,
    )
    .bind(ROOT_ORG_ID)
    .bind(station_kinds)
    .execute(pool)
    .await
    .expect("failed to seed depots");
}

/// A sensor model without abilities, for a module list that ships none.
/// Called again with the same name it returns the same model.
pub async fn insert_sensor_model(app: &TestApp, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO sensor_models (id, name) VALUES ($1, $2)
         ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .bind(Uuid::now_v7())
    .bind(name)
    .fetch_one(&app.db_pool)
    .await
    .expect("test fixture inserts a sensor model")
}

/// Creates an organization through the API (needs an unrestricted caller).
pub async fn child_org(app: &TestApp, name: &str, parent: Uuid) -> Uuid {
    let created: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &json!({ "name": name, "parent_id": parent.to_string() }),
        )
        .await
        .json()
        .await
        .unwrap();
    Uuid::parse_str(created["id"].as_str().unwrap()).unwrap()
}

/// Writes an organization as a row, for tests whose callers hold no right on organizations.
pub async fn insert_org(app: &TestApp, parent: Uuid, name: &str) -> Uuid {
    let id = Uuid::now_v7();
    insert_org_with_id(app, id, parent, name).await;
    id
}

pub async fn insert_org_with_id(app: &TestApp, id: Uuid, parent: Uuid, name: &str) {
    sqlx::query("INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(parent)
        .bind(name)
        .execute(&app.db_pool)
        .await
        .expect("test fixture inserts an organization");
}

pub const TBZ_ORG_ID: Uuid = Uuid::from_u128(0x0198_0000_0000_7000_8000_0000_0000_0002);
pub const TBZ_SUB_ORG_ID: Uuid = Uuid::from_u128(0x0198_0000_0000_7000_8000_0000_0000_0003);

/// "TBZ" with a fixed id directly below the root.
pub async fn insert_tbz_org(app: &TestApp) {
    insert_org_with_id(app, TBZ_ORG_ID, ROOT_ORG_ID, "TBZ").await;
}

/// `root → {tbz → sub, sibling}`; returns the sibling's id.
pub async fn seed_transfer_orgs(app: &TestApp) -> Uuid {
    insert_tbz_org(app).await;
    insert_org_with_id(app, TBZ_SUB_ORG_ID, TBZ_ORG_ID, "TBZ Unter-Org").await;
    insert_org(app, ROOT_ORG_ID, "Geschwister-Org").await
}

pub struct ScopeOrgs {
    pub tbz: Uuid,
    pub firma_a: Uuid,
    pub firma_b: Uuid,
}

/// `root → tbz → {firma_a, firma_b}`
pub async fn seed_scope_orgs(app: &TestApp) -> ScopeOrgs {
    let tbz = insert_org(app, ROOT_ORG_ID, "TBZ").await;
    ScopeOrgs {
        tbz,
        firma_a: insert_org(app, tbz, "Firma A").await,
        firma_b: insert_org(app, tbz, "Firma B").await,
    }
}

/// Sets a module's own switch for `org` through the API; `None` inherits again.
pub async fn switch_module(app: &TestApp, module: &str, org: Uuid, enabled: Option<bool>) {
    let res = app
        .put_json(
            &format!("/api/v1/organizations/{org}/modules"),
            &json!({ "modules": { module: enabled } }),
        )
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
}

/// Creates a transporter in the root organization with the given capacities.
pub async fn create_vehicle_with(app: &TestApp, capacities: serde_json::Value) -> Uuid {
    let plate = format!("FL-{}", &Uuid::now_v7().simple().to_string()[..8]);
    let res = app
        .post_json(
            "/api/v1/vehicles",
            &json!({
                "number_plate": plate,
                "description": "",
                "capacities": capacities,
                "type": "transporter",
                "model": "X",
                "availability": "available",
                "driving_license": "B",
                "height": 2.0, "width": 2.0, "length": 5.0, "weight": 3.5
            }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    res.json::<serde_json::Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

/// Seeds a role named `role_name` with exactly `permissions` in `org` and a
/// user holding it. Returns (user_id, bearer token).
pub async fn seed_user_in_org(
    harness: &AuthHarness,
    app: &TestApp,
    org: Uuid,
    role_name: &str,
    permissions: &[&str],
) -> (Uuid, String) {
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
    let user_id = assign_new_user(app, org, role_id).await;
    (
        user_id,
        harness.sign_token(json!({ "sub": user_id.to_string() })),
    )
}

/// Seeds a copy of the administrator template in `org` and a user holding it.
pub async fn seed_org_admin(harness: &AuthHarness, app: &TestApp, org_id: Uuid) -> String {
    let role_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO roles (id, organization_id, name, permissions)
           SELECT gen_random_uuid(), $1, 'Org-Admin', permissions FROM roles WHERE organization_id IS NULL AND template_key = 'administrator'
           RETURNING id"#,
        org_id
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    let user_id = assign_new_user(app, org_id, role_id).await;
    harness.sign_token(json!({ "sub": user_id.to_string() }))
}

async fn assign_new_user(app: &TestApp, org: Uuid, role_id: Uuid) -> Uuid {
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
    user_id
}

/// Seeds an org below ROOT, a role with exactly `permissions`, and a user
/// holding it. Returns (org_id, bearer token).
pub async fn seed_user_with_permissions(
    harness: &AuthHarness,
    app: &TestApp,
    org_name: &str,
    permissions: &[&str],
) -> (Uuid, String) {
    let (org_id, token, _user_id) =
        seed_user_with_permissions_and_id(harness, app, org_name, permissions).await;
    (org_id, token)
}

/// Same as [`seed_user_with_permissions`], but also hands back the seeded
/// user's id so a caller can mock its Keycloak identity via
/// `AuthHarness::mock_identity_lookups`.
pub async fn seed_user_with_permissions_and_id(
    harness: &AuthHarness,
    app: &TestApp,
    org_name: &str,
    permissions: &[&str],
) -> (Uuid, String, Uuid) {
    let org_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO organizations (id, parent_id, name) VALUES (gen_random_uuid(), $1::uuid, $2) RETURNING id"#,
        ROOT_ORG_ID,
        org_name
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    let (user_id, token) = seed_user_in_org(harness, app, org_id, "Test-Rolle", permissions).await;
    (org_id, token, user_id)
}
