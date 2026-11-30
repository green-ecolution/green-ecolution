use serde_json::{Value, json};
use uuid::Uuid;

use crate::helpers::modules;
use testkit::auth::AuthHarness;
use testkit::{ROOT_ORG_ID, TestApp, set_module};

const SCOPE_HEADER: &str = "X-Organization-Scope";

struct OrgTree {
    tbz: Uuid,
    firma_a: Uuid,
    firma_b: Uuid,
}

async fn insert_org(app: &TestApp, parent: Uuid, name: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(parent)
        .bind(name)
        .execute(&app.db_pool)
        .await
        .unwrap();
    id
}

/// `root → tbz → {firma_a, firma_b}`
async fn seed_org_tree(app: &TestApp) -> OrgTree {
    let tbz = insert_org(app, ROOT_ORG_ID, "TBZ").await;
    OrgTree {
        tbz,
        firma_a: insert_org(app, tbz, "Firma A").await,
        firma_b: insert_org(app, tbz, "Firma B").await,
    }
}

async fn seed_user(harness: &AuthHarness, app: &TestApp, org: Uuid, perms: &[&str]) -> String {
    let role_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO roles (id, organization_id, name, permissions) VALUES ($1, $2, 'Scope-Rolle', $3)",
    )
    .bind(role_id)
    .bind(org)
    .bind(perms.iter().map(|p| p.to_string()).collect::<Vec<_>>())
    .execute(&app.db_pool)
    .await
    .unwrap();
    let user_id = Uuid::new_v4();
    sqlx::query("INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(org)
        .execute(&app.db_pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO role_assignments (user_id, role_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(role_id)
        .execute(&app.db_pool)
        .await
        .unwrap();
    harness.sign_token(json!({ "sub": user_id.to_string() }))
}

#[tokio::test]
async fn waste_bin_list_respects_scope() {
    let (harness, app) = testkit::auth::spawn_with_auth(modules()).await;
    let orgs = seed_org_tree(&app).await;
    set_module(&app, orgs.tbz, "waste", true, true).await;
    for (number, org) in [("SC-A", orgs.firma_a), ("SC-B", orgs.firma_b)] {
        sqlx::query(
            "INSERT INTO waste_bins (id, number, latitude, longitude, geometry, volume_liters, depth_cm, organization_id)
             VALUES ($1, $2, 54.79, 9.44, ST_SetSRID(ST_MakePoint(9.44, 54.79), 4326), 1100, 120, $3)",
        )
        .bind(Uuid::now_v7())
        .bind(number)
        .bind(org)
        .execute(&app.db_pool)
        .await
        .unwrap();
    }
    let token = seed_user(&harness, &app, orgs.tbz, &["waste_bin:read"]).await;

    let resp = reqwest::Client::new()
        .get(format!("{}/api/v1/waste-bins", app.address))
        .bearer_auth(&token)
        .header(SCOPE_HEADER, orgs.firma_a.to_string())
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let numbers: Vec<&str> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["number"].as_str().unwrap())
        .collect();
    assert_eq!(numbers, vec!["SC-A"]);
}
