use serde_json::json;
use uuid::Uuid;

use crate::helpers::{insert_thing, level_model_id, spawn_active, thing_target};
use testkit::TestApp;

const ROOT_ORG: &str = "01980000-0000-7000-8000-000000000001";
const TBZ_ORG: &str = "01980000-0000-7000-8000-000000000002";

async fn insert_tbz_org(app: &TestApp) {
    sqlx::query!(
        "INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, 'TBZ')",
        uuid::Uuid::parse_str(TBZ_ORG).unwrap(),
        uuid::Uuid::parse_str(ROOT_ORG).unwrap(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

fn sensor_payload(id: &str, model_id: Uuid, org: Option<&str>) -> serde_json::Value {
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

async fn insert_thing_in(app: &TestApp, label: &str, organization_id: &str) -> Uuid {
    insert_thing(app, Uuid::parse_str(organization_id).unwrap(), label).await
}

#[tokio::test]
async fn create_sensor_response_carries_organization_id() {
    let app = spawn_active().await;
    insert_tbz_org(&app).await;
    let model_id = level_model_id(&app).await;

    let resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-001", model_id, Some(TBZ_ORG)),
        )
        .await;
    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["organization_id"], TBZ_ORG);
}

#[tokio::test]
async fn activate_sensor_on_target_from_foreign_org_is_unprocessable() {
    let app = spawn_active().await;
    insert_tbz_org(&app).await;
    let model_id = level_model_id(&app).await;

    let sensor_resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-002", model_id, Some(TBZ_ORG)),
        )
        .await;
    assert_eq!(sensor_resp.status(), 201);

    // thing lives in ROOT, sensor lives in TBZ -> org mismatch.
    let thing = insert_thing_in(&app, "SCOPE-S-002", ROOT_ORG).await;

    let resp = app
        .post_json(
            "/api/v1/sensors/eui-scope-002/activate",
            &thing_target(thing),
        )
        .await;
    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "organization_mismatch.sensor_vs_target");
}

#[tokio::test]
async fn activate_sensor_on_target_from_same_org_returns_200() {
    let app = spawn_active().await;
    insert_tbz_org(&app).await;
    let model_id = level_model_id(&app).await;

    let sensor_resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-003", model_id, Some(TBZ_ORG)),
        )
        .await;
    assert_eq!(sensor_resp.status(), 201);

    let thing = insert_thing_in(&app, "SCOPE-S-003", TBZ_ORG).await;

    let resp = app
        .post_json(
            "/api/v1/sensors/eui-scope-003/activate",
            &thing_target(thing),
        )
        .await;
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn reassign_sensor_to_target_from_foreign_org_is_unprocessable() {
    let app = spawn_active().await;
    insert_tbz_org(&app).await;
    let model_id = level_model_id(&app).await;

    let sensor_resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-004", model_id, Some(TBZ_ORG)),
        )
        .await;
    assert_eq!(sensor_resp.status(), 201);

    let own_thing = insert_thing_in(&app, "SCOPE-S-004A", TBZ_ORG).await;
    let activate_resp = app
        .post_json(
            "/api/v1/sensors/eui-scope-004/activate",
            &thing_target(own_thing),
        )
        .await;
    assert_eq!(activate_resp.status(), 200);

    let foreign_thing = insert_thing_in(&app, "SCOPE-S-004B", ROOT_ORG).await;
    let resp = app
        .put_json(
            "/api/v1/sensors/eui-scope-004/target",
            &thing_target(foreign_thing),
        )
        .await;
    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "organization_mismatch.sensor_vs_target");
}
