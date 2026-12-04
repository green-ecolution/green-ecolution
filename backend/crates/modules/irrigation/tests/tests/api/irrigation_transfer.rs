use serde_json::json;
use uuid::Uuid;

use crate::helpers::{IrrigationFixtures, spawn_app, spawn_with_auth, tree_target};
use testkit::{TBZ_ORG_ID, TBZ_SUB_ORG_ID};
use testkit::{TestApp, seed_org_admin, seed_transfer_orgs};

fn tree_payload(number: &str, org: Uuid) -> serde_json::Value {
    json!({
        "species": "Quercus robur", "number": number, "planting_year": 2024,
        "latitude": 54.79, "longitude": 9.44, "description": "",
        "organization_id": org,
    })
}

fn cluster_payload(tree_ids: &[&str], org: Uuid) -> serde_json::Value {
    json!({
        "name": "Transfer Cluster",
        "address": "Am Testfeld 1",
        "description": "",
        "soil_condition": "Su3",
        "tree_ids": tree_ids,
        "organization_id": org,
    })
}

fn sensor_payload(id: &str, model_id: Uuid, org: Uuid) -> serde_json::Value {
    json!({
        "id": id,
        "sensor_type": "lorawan",
        "model_id": model_id,
        "organization_id": org,
        "lorawan": {
            "serial_number": "SN-TRANSFER",
            "dev_eui": "a81758fffe0c3b52",
            "app_eui": "70b3d57ed00abcd1",
            "app_key": "00112233445566778899aabbccddeeff"
        }
    })
}

async fn create_tree(app: &TestApp, number: &str, org: Uuid) -> String {
    let resp = app
        .post_json("/api/v1/trees", &tree_payload(number, org))
        .await;
    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    body["id"].as_str().unwrap().to_owned()
}

async fn create_cluster(app: &TestApp, tree_ids: &[&str], org: Uuid) -> String {
    let resp = app
        .post_json("/api/v1/clusters", &cluster_payload(tree_ids, org))
        .await;
    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    body["id"].as_str().unwrap().to_owned()
}

async fn create_sensor(app: &TestApp, id: &str, org: Uuid) {
    let model_id = app.ecodrizzler_model_id().await;
    let resp = app
        .post_json("/api/v1/sensors", &sensor_payload(id, model_id, org))
        .await;
    assert_eq!(resp.status(), 201);
}

async fn activate_sensor(app: &TestApp, sensor_id: &str, tree_id: &str) {
    let resp = app
        .post_json(
            &format!("/api/v1/sensors/{sensor_id}/activate"),
            &tree_target(tree_id),
        )
        .await;
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn transfer_clusterless_tree_cascades_attached_sensor() {
    let app = spawn_app().await;
    seed_transfer_orgs(&app).await;

    let sensor_id = "eui-transfer-a";
    create_sensor(&app, sensor_id, TBZ_ORG_ID).await;
    let tree_id = create_tree(&app, "TRANSFER-A-001", TBZ_ORG_ID).await;
    activate_sensor(&app, sensor_id, &tree_id).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/trees/{tree_id}/organization"),
            &json!({ "organization_id": TBZ_SUB_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 204);

    let tree_resp = app.get(&format!("/api/v1/trees/{tree_id}")).await;
    let tree: serde_json::Value = tree_resp.json().await.unwrap();
    assert_eq!(tree["organization_id"], TBZ_SUB_ORG_ID.to_string());

    let sensor_resp = app.get(&format!("/api/v1/sensors/{sensor_id}")).await;
    let sensor: serde_json::Value = sensor_resp.json().await.unwrap();
    assert_eq!(sensor["organization_id"], TBZ_SUB_ORG_ID.to_string());
}

#[tokio::test]
async fn transferring_to_an_unknown_organization_is_not_found() {
    // Login-free app: with login, a target the caller cannot reach answers 403.
    let app = spawn_app().await;
    seed_transfer_orgs(&app).await;
    let tree_id = create_tree(&app, "TRANSFER-UNKNOWN-001", TBZ_ORG_ID).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/trees/{tree_id}/organization"),
            &json!({ "organization_id": uuid::Uuid::now_v7() }),
        )
        .await;
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn transfer_tree_in_cluster_returns_409() {
    let app = spawn_app().await;
    seed_transfer_orgs(&app).await;

    let tree_id = create_tree(&app, "TRANSFER-B-001", TBZ_ORG_ID).await;
    let _cluster_id = create_cluster(&app, &[&tree_id], TBZ_ORG_ID).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/trees/{tree_id}/organization"),
            &json!({ "organization_id": TBZ_SUB_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 409);
}

#[tokio::test]
async fn transfer_cluster_cascades_to_trees_and_sensors() {
    let app = spawn_app().await;
    seed_transfer_orgs(&app).await;

    let sensor_id = "eui-transfer-cluster-a";
    create_sensor(&app, sensor_id, TBZ_ORG_ID).await;
    let tree_id = create_tree(&app, "TRANSFER-CLUSTER-A-001", TBZ_ORG_ID).await;
    activate_sensor(&app, sensor_id, &tree_id).await;
    let cluster_id = create_cluster(&app, &[&tree_id], TBZ_ORG_ID).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/clusters/{cluster_id}/organization"),
            &json!({ "organization_id": TBZ_SUB_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 204);

    let cluster_resp = app.get(&format!("/api/v1/clusters/{cluster_id}")).await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    assert_eq!(cluster["organization_id"], TBZ_SUB_ORG_ID.to_string());

    let tree_resp = app.get(&format!("/api/v1/trees/{tree_id}")).await;
    let tree: serde_json::Value = tree_resp.json().await.unwrap();
    assert_eq!(tree["organization_id"], TBZ_SUB_ORG_ID.to_string());

    let sensor_resp = app.get(&format!("/api/v1/sensors/{sensor_id}")).await;
    let sensor: serde_json::Value = sensor_resp.json().await.unwrap();
    assert_eq!(sensor["organization_id"], TBZ_SUB_ORG_ID.to_string());
}

#[tokio::test]
async fn tree_transfer_requires_update_permission_in_the_target_organization() {
    let (harness, app) = spawn_with_auth().await;
    let sibling_org = seed_transfer_orgs(&app).await;

    let admin_token = seed_org_admin(&harness, &app, TBZ_ORG_ID).await;

    let tree_resp = reqwest::Client::new()
        .post(format!("{}/api/v1/trees", app.address))
        .bearer_auth(&admin_token)
        .json(&tree_payload("TRANSFER-E-001", TBZ_ORG_ID))
        .send()
        .await
        .unwrap();
    assert_eq!(tree_resp.status(), 201);
    let tree: serde_json::Value = tree_resp.json().await.unwrap();
    let tree_id = tree["id"].as_str().unwrap();

    // The admin has tree:update in TBZ_ORG_ID (source) and its subtree, but the
    // sibling org sits outside that subtree, so the target-org check fails.
    let resp = reqwest::Client::new()
        .patch(format!(
            "{}/api/v1/trees/{tree_id}/organization",
            app.address
        ))
        .bearer_auth(&admin_token)
        .json(&json!({ "organization_id": sibling_org }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[tokio::test]
async fn transfer_tree_invisible_to_foreign_org_returns_404() {
    let (harness, app) = spawn_with_auth().await;
    let sibling_org = seed_transfer_orgs(&app).await;

    let admin_token = seed_org_admin(&harness, &app, TBZ_ORG_ID).await;
    let tree_resp = reqwest::Client::new()
        .post(format!("{}/api/v1/trees", app.address))
        .bearer_auth(&admin_token)
        .json(&tree_payload("TRANSFER-F-001", TBZ_ORG_ID))
        .send()
        .await
        .unwrap();
    assert_eq!(tree_resp.status(), 201);
    let tree: serde_json::Value = tree_resp.json().await.unwrap();
    let tree_id = tree["id"].as_str().unwrap();

    // The sibling org's admin has tree:update, just not over TBZ_ORG_ID's
    // subtree — the tree must be indistinguishable from a missing one.
    let foreign_admin_token = seed_org_admin(&harness, &app, sibling_org).await;
    let resp = reqwest::Client::new()
        .patch(format!(
            "{}/api/v1/trees/{tree_id}/organization",
            app.address
        ))
        .bearer_auth(&foreign_admin_token)
        .json(&json!({ "organization_id": sibling_org }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "invisible tree must read as 404");
}

/// Delegation-via-transfer acceptance test: the parent org (TBZ) keeps
/// unrestricted read/write/transfer control over resources owned by a child
/// org (the contracted company) purely through its subtree-scoped grant —
/// no share of any kind is involved.
#[tokio::test]
async fn tbz_admin_manages_and_transfers_child_org_trees_via_subtree_grant() {
    let (harness, app) = spawn_with_auth().await;
    seed_transfer_orgs(&app).await;

    let admin_token = seed_org_admin(&harness, &app, TBZ_ORG_ID).await;
    let client = reqwest::Client::new();

    // A tree owned by the child org — the TBZ admin's grant is rooted at
    // TBZ_ORG_ID but reaches TBZ_SUB_ORG_ID as its subtree.
    let owned_by_child: serde_json::Value = client
        .post(format!("{}/api/v1/trees", app.address))
        .bearer_auth(&admin_token)
        .json(&tree_payload("DELEGATION-A-001", TBZ_SUB_ORG_ID))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let child_tree_id = owned_by_child["id"].as_str().unwrap();

    let get_resp = client
        .get(format!("{}/api/v1/trees/{child_tree_id}", app.address))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    assert_eq!(get_resp.status(), 200, "TBZ admin must read the child tree");

    let update_resp = client
        .put(format!("{}/api/v1/trees/{child_tree_id}", app.address))
        .bearer_auth(&admin_token)
        .json(&json!({
            "species": "Quercus robur", "number": "DELEGATION-A-001-RENAMED",
            "planting_year": 2024, "latitude": 54.79, "longitude": 9.44,
            "description": "Verwaltet durch TBZ",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        update_resp.status(),
        200,
        "TBZ admin must update the child tree"
    );

    let delete_resp = client
        .delete(format!("{}/api/v1/trees/{child_tree_id}", app.address))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    assert_eq!(
        delete_resp.status(),
        204,
        "TBZ admin must delete the child tree"
    );

    // A second child-org tree, transferred unilaterally back to TBZ.
    let to_transfer_back: serde_json::Value = client
        .post(format!("{}/api/v1/trees", app.address))
        .bearer_auth(&admin_token)
        .json(&tree_payload("DELEGATION-A-002", TBZ_SUB_ORG_ID))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let tree_id = to_transfer_back["id"].as_str().unwrap();

    let transfer_resp = client
        .patch(format!(
            "{}/api/v1/trees/{tree_id}/organization",
            app.address
        ))
        .bearer_auth(&admin_token)
        .json(&json!({ "organization_id": TBZ_ORG_ID }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        transfer_resp.status(),
        204,
        "TBZ admin must transfer the child tree back unilaterally"
    );

    let after_transfer: serde_json::Value = client
        .get(format!("{}/api/v1/trees/{tree_id}", app.address))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(after_transfer["organization_id"], TBZ_ORG_ID.to_string());
}
