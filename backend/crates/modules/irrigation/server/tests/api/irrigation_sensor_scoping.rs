use crate::helpers::{IrrigationFixtures, spawn_app, spawn_with_auth, tree_target};
use serde_json::json;
use testkit::{TestApp, seed_user_with_permissions};
use uuid::Uuid;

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

async fn insert_tree(app: &TestApp, number: &str, organization_id: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
        VALUES ($1, 2020, 'Eiche', $2, $3, $4, ST_SetSRID(ST_MakePoint($4, $3), 4326), 'Test', $5)"#,
        id,
        number,
        54.79_f64,
        9.45_f64,
        uuid::Uuid::parse_str(organization_id).unwrap(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    id
}

fn tree_update_payload(number: &str, sensor_id: Option<&str>) -> serde_json::Value {
    let mut p = json!({
        "species": "Quercus robur", "number": number, "planting_year": 2024,
        "latitude": 54.79, "longitude": 9.44, "description": ""
    });
    if let Some(sensor_id) = sensor_id {
        p["sensor_id"] = json!(sensor_id);
    }
    p
}

fn tree_create_payload(
    number: &str,
    organization_id: &str,
    sensor_id: Option<&str>,
) -> serde_json::Value {
    let mut p = tree_update_payload(number, sensor_id);
    p["organization_id"] = json!(organization_id);
    p
}

#[tokio::test]
async fn update_tree_with_sensor_from_foreign_org_is_unprocessable() {
    let app = spawn_app().await;
    insert_tbz_org(&app).await;
    let model_id = app.ecodrizzler_model_id().await;

    // sensor lives in TBZ, tree lives in ROOT -> org mismatch.
    let sensor_resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-005", model_id, Some(TBZ_ORG)),
        )
        .await;
    assert_eq!(sensor_resp.status(), 201);

    let tree_id = insert_tree(&app, "SCOPE-S-005", ROOT_ORG).await;

    let resp = app
        .put_json(
            &format!("/api/v1/trees/{tree_id}"),
            &tree_update_payload("SCOPE-S-005", Some("eui-scope-005")),
        )
        .await;
    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "organization_mismatch.sensor_vs_target");
}

#[tokio::test]
async fn create_tree_with_sensor_from_foreign_org_is_unprocessable() {
    let app = spawn_app().await;
    insert_tbz_org(&app).await;
    let model_id = app.ecodrizzler_model_id().await;

    // sensor lives in TBZ, tree is created in ROOT -> org mismatch.
    let sensor_resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-006", model_id, Some(TBZ_ORG)),
        )
        .await;
    assert_eq!(sensor_resp.status(), 201);

    let resp = app
        .post_json(
            "/api/v1/trees",
            &tree_create_payload("SCOPE-S-006", ROOT_ORG, Some("eui-scope-006")),
        )
        .await;
    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "organization_mismatch.sensor_vs_target");
}

#[tokio::test]
async fn update_tree_with_sensor_from_same_org_returns_200() {
    let app = spawn_app().await;
    insert_tbz_org(&app).await;
    let model_id = app.ecodrizzler_model_id().await;

    let sensor_resp = app
        .post_json(
            "/api/v1/sensors",
            &sensor_payload("eui-scope-007", model_id, Some(TBZ_ORG)),
        )
        .await;
    assert_eq!(sensor_resp.status(), 201);

    let tree_id = insert_tree(&app, "SCOPE-S-007", TBZ_ORG).await;

    let resp = app
        .put_json(
            &format!("/api/v1/trees/{tree_id}"),
            &tree_update_payload("SCOPE-S-007", Some("eui-scope-007")),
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
