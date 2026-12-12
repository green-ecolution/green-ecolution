use serde_json::json;
use uuid::Uuid;

use crate::helpers::{IrrigationFixtures, spawn_app, stored_state, tree_target};
use testkit::{TBZ_ORG_ID, TBZ_SUB_ORG_ID};
use testkit::{TestApp, seed_transfer_orgs};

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
        .post_json(
            "/api/v1/irrigation/clusters",
            &cluster_payload(tree_ids, org),
        )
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
async fn transfer_of_a_clustered_tree_is_409_while_irrigation_is_on() {
    let app = spawn_app().await;
    seed_transfer_orgs(&app).await;

    let tree_id = create_tree(&app, "TRANSFER-B-001", TBZ_ORG_ID).await;
    let cluster_id = create_cluster(&app, &[&tree_id], TBZ_ORG_ID).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/trees/{tree_id}/organization"),
            &json!({ "organization_id": TBZ_SUB_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 409);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "irrigation.tree.in_cluster");

    let tree: serde_json::Value = app
        .get(&format!("/api/v1/trees/{tree_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(tree["organization_id"], TBZ_ORG_ID.to_string());
    assert_eq!(
        stored_state(&app, &tree_id).await.unwrap().cluster_id,
        Some(Uuid::parse_str(&cluster_id).unwrap())
    );
}

#[tokio::test]
async fn a_cluster_transfer_moves_its_trees_and_their_sensors() {
    let app = spawn_app().await;
    seed_transfer_orgs(&app).await;

    let sensor_id = "eui-transfer-cluster-a";
    create_sensor(&app, sensor_id, TBZ_ORG_ID).await;
    let tree_id = create_tree(&app, "TRANSFER-CLUSTER-A-001", TBZ_ORG_ID).await;
    let other_tree = create_tree(&app, "TRANSFER-CLUSTER-A-002", TBZ_ORG_ID).await;
    activate_sensor(&app, sensor_id, &tree_id).await;
    let cluster_id = create_cluster(&app, &[&tree_id, &other_tree], TBZ_ORG_ID).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/irrigation/clusters/{cluster_id}/organization"),
            &json!({ "organization_id": TBZ_SUB_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 204);

    let cluster_resp = app
        .get(&format!("/api/v1/irrigation/clusters/{cluster_id}"))
        .await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    assert_eq!(cluster["organization_id"], TBZ_SUB_ORG_ID.to_string());

    for tree in [&tree_id, &other_tree] {
        let tree_resp = app.get(&format!("/api/v1/trees/{tree}")).await;
        let body: serde_json::Value = tree_resp.json().await.unwrap();
        assert_eq!(body["organization_id"], TBZ_SUB_ORG_ID.to_string());
        assert_eq!(
            stored_state(&app, tree).await.unwrap().cluster_id,
            Some(Uuid::parse_str(&cluster_id).unwrap()),
            "the trees move along inside their cluster"
        );
    }

    let sensor_resp = app.get(&format!("/api/v1/sensors/{sensor_id}")).await;
    let sensor: serde_json::Value = sensor_resp.json().await.unwrap();
    assert_eq!(sensor["organization_id"], TBZ_SUB_ORG_ID.to_string());
}
