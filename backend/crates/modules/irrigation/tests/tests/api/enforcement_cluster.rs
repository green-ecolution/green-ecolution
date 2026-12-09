use serde_json::json;
use uuid::Uuid;

use crate::helpers::spawn_with_auth;
use testkit::{seed_user_in_org, seed_user_with_permissions};

fn cluster_payload(org: Uuid) -> serde_json::Value {
    json!({
        "name": "Enforcement Cluster",
        "address": "Am Testfeld 1",
        "description": "",
        "soil_condition": "Su3",
        "tree_ids": [],
        "organization_id": org,
    })
}

#[tokio::test]
async fn foreign_org_sees_no_clusters_and_gets_404_on_detail() {
    let (harness, app) = spawn_with_auth().await;
    let (org_a, token_a) = seed_user_with_permissions(
        &harness,
        &app,
        "Org A",
        &["tree_cluster:read", "tree_cluster:create"],
    )
    .await;
    let (_org_b, token_b) =
        seed_user_with_permissions(&harness, &app, "Org B", &["tree_cluster:read"]).await;
    let client = reqwest::Client::new();

    let created: serde_json::Value = client
        .post(format!("{}/api/v1/irrigation/clusters", app.address))
        .bearer_auth(&token_a)
        .json(&cluster_payload(org_a))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let cluster_id = created["id"].as_str().unwrap().to_owned();

    let list_b: serde_json::Value = client
        .get(format!("{}/api/v1/irrigation/clusters", app.address))
        .bearer_auth(&token_b)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list_b["data"].as_array().unwrap().len(), 0);

    let detail_b = client
        .get(format!(
            "{}/api/v1/irrigation/clusters/{cluster_id}",
            app.address
        ))
        .bearer_auth(&token_b)
        .send()
        .await
        .unwrap();
    assert_eq!(detail_b.status(), 404);

    let list_a: serde_json::Value = client
        .get(format!("{}/api/v1/irrigation/clusters", app.address))
        .bearer_auth(&token_a)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list_a["data"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn visible_without_update_permission_yields_403() {
    let (harness, app) = spawn_with_auth().await;
    let (org, token_admin) = seed_user_with_permissions(
        &harness,
        &app,
        "Org",
        &[
            "tree_cluster:read",
            "tree_cluster:create",
            "tree_cluster:update",
        ],
    )
    .await;
    let (_, token_reader) =
        seed_user_in_org(&harness, &app, org, "Reader", &["tree_cluster:read"]).await;

    let client = reqwest::Client::new();
    let created: serde_json::Value = client
        .post(format!("{}/api/v1/irrigation/clusters", app.address))
        .bearer_auth(&token_admin)
        .json(&cluster_payload(org))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let cluster_id = created["id"].as_str().unwrap();

    let resp = client
        .put(format!(
            "{}/api/v1/irrigation/clusters/{cluster_id}",
            app.address
        ))
        .bearer_auth(&token_reader)
        .json(&json!({
            "name": "Anders",
            "address": "Am Testfeld 1",
            "description": "",
            "soil_condition": "Su3",
            "tree_ids": [],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403, "visible but not updatable");
}
