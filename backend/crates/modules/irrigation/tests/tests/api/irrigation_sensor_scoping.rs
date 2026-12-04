use crate::helpers::{
    IrrigationFixtures, NewTree, insert_tree, spawn_app, spawn_with_auth, tree_target,
};
use serde_json::json;
use testkit::{TBZ_ORG_ID, insert_tbz_org, seed_user_with_permissions};
use uuid::Uuid;

fn sensor_payload(id: &str, model_id: Uuid, org: Option<Uuid>) -> serde_json::Value {
    let mut p = json!({
        "id": id,
        "sensor_type": "lorawan",
        "model_id": model_id,
        "lorawan": {
            "serial_number": "SN-SCOPE",
            "dev_eui": "a81758fffe0c3b52",
            "app_eui": "70b3d57ed00abcd1",
            "app_key": "00112233445566778899aabbccddeeff"
        }
    });
    if let Some(org) = org {
        p["organization_id"] = json!(org);
    }
    p
}

#[tokio::test]
async fn activating_a_sensor_on_a_tree_of_another_org_is_unprocessable() {
    let app = spawn_app().await;
    insert_tbz_org(&app).await;
    let model_id = app.ecodrizzler_model_id().await;

    // sensor lives in TBZ, tree lives in ROOT -> org mismatch.
    let sensor_resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-005", model_id, Some(TBZ_ORG_ID)),
        )
        .await;
    assert_eq!(sensor_resp.status(), 201);

    let tree_id = insert_tree(&app, NewTree::numbered("SCOPE-S-005")).await;

    let resp = app
        .post_json(
            "/api/v1/sensors/eui-scope-005/activate",
            &tree_target(tree_id),
        )
        .await;
    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "organization_mismatch.sensor_vs_target");
}

#[tokio::test]
async fn activating_a_sensor_on_a_tree_of_the_same_org_returns_200() {
    let app = spawn_app().await;
    insert_tbz_org(&app).await;
    let model_id = app.ecodrizzler_model_id().await;

    let sensor_resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-007", model_id, Some(TBZ_ORG_ID)),
        )
        .await;
    assert_eq!(sensor_resp.status(), 201);

    let tree_id = insert_tree(&app, NewTree::numbered("SCOPE-S-007").in_org(TBZ_ORG_ID)).await;

    let resp = app
        .post_json(
            "/api/v1/sensors/eui-scope-007/activate",
            &tree_target(tree_id),
        )
        .await;
    assert_eq!(resp.status(), 200);
}

fn org_sensor_payload(id: &str, model_id: Uuid, org: Uuid) -> serde_json::Value {
    json!({
        "id": id,
        "sensor_type": "lorawan",
        "model_id": model_id,
        "organization_id": org,
        "lorawan": {
            "serial_number": "SN-ENFORCE",
            "dev_eui": "a81758fffe0c3b52",
            "app_eui": "70b3d57ed00abcd1",
            "app_key": "00112233445566778899aabbccddeeff"
        }
    })
}

fn tree_payload(number: &str, org: Uuid) -> serde_json::Value {
    json!({
        "species": "Tilia", "number": number, "planting_year": 2024,
        "latitude": 54.79, "longitude": 9.44, "description": "",
        "organization_id": org,
    })
}

#[tokio::test]
async fn activate_by_user_without_tree_update_yields_403() {
    let (harness, app) = spawn_with_auth().await;
    let model_id = app.ecodrizzler_model_id().await;
    let (org, token) = seed_user_with_permissions(
        &harness,
        &app,
        "Org",
        &[
            "sensor:read",
            "sensor:create",
            "sensor:update",
            "tree:read",
            "tree:create",
        ],
    )
    .await;
    let client = reqwest::Client::new();

    let sensor: serde_json::Value = client
        .post(format!("{}/api/v1/sensors", app.address))
        .bearer_auth(&token)
        .json(&org_sensor_payload("eui-enforce-003", model_id, org))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let sensor_id = sensor["id"].as_str().unwrap().to_owned();

    let tree: serde_json::Value = client
        .post(format!("{}/api/v1/trees", app.address))
        .bearer_auth(&token)
        .json(&tree_payload("ENFORCE-003", org))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let tree_id = tree["id"].as_str().unwrap().to_owned();

    let activate_resp = client
        .post(format!(
            "{}/api/v1/sensors/{sensor_id}/activate",
            app.address
        ))
        .bearer_auth(&token)
        .json(&tree_target(&tree_id))
        .send()
        .await
        .unwrap();
    assert_eq!(
        activate_resp.status(),
        403,
        "sensor:update alone must not be enough - tree:update is also required"
    );
}
