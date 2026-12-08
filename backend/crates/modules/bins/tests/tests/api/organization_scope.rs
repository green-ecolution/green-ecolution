use serde_json::Value;
use uuid::Uuid;

use crate::helpers::{insert_bin, modules};
use testkit::auth::AuthHarness;
use testkit::{TestApp, seed_scope_orgs, seed_user_in_org, set_module};

const SCOPE_HEADER: &str = "X-Organization-Scope";

async fn seed_user(harness: &AuthHarness, app: &TestApp, org: Uuid, perms: &[&str]) -> String {
    seed_user_in_org(harness, app, org, "Scope-Rolle", perms)
        .await
        .1
}

#[tokio::test]
async fn bin_list_respects_scope() {
    let (harness, app) = testkit::auth::spawn_with_auth(modules()).await;
    let orgs = seed_scope_orgs(&app).await;
    set_module(&app, orgs.tbz, "bins", true, true).await;
    for (number, org) in [("SC-A", orgs.firma_a), ("SC-B", orgs.firma_b)] {
        insert_bin(&app, number, org).await;
    }
    let token = seed_user(&harness, &app, orgs.tbz, &["waste_bin:read"]).await;

    let resp = reqwest::Client::new()
        .get(format!("{}/api/v1/bins", app.address))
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
