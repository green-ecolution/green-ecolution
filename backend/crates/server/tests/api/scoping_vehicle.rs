use serde_json::json;
use uuid::Uuid;

use crate::helpers::{spawn_active, spawn_active_with_auth};
use testkit::TBZ_ORG_ID;
use testkit::test_module::THING_LOAD;

fn vehicle_payload(plate: &str, org: Option<Uuid>) -> serde_json::Value {
    let mut p = json!({
        "number_plate": plate,
        "description": "Testfahrzeug",
        "capacities": { THING_LOAD: 5000.0 },
        "model": "MAN TGS",
        "availability": "available",
        "type": "transporter",
        "driving_license": "C",
        "height": 3.2,
        "width": 2.5,
        "length": 8.0,
        "weight": 12000.0
    });
    if let Some(org) = org {
        p["organization_id"] = json!(org);
    }
    p
}

#[tokio::test]
async fn create_vehicle_stores_explicit_organization() {
    let app = spawn_active().await;
    // demo bypass: unrestricted, explicit org wins
    testkit::insert_tbz_org(&app).await;
    let resp = app
        .post_json(
            "/api/v1/vehicles",
            &vehicle_payload("SCOPE-001", Some(TBZ_ORG_ID)),
        )
        .await;
    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["organization_id"], TBZ_ORG_ID.to_string());
}

#[tokio::test]
async fn create_vehicle_defaults_to_root_in_demo_mode() {
    let app = spawn_active().await;
    let resp = app
        .post_json("/api/v1/vehicles", &vehicle_payload("SCOPE-002", None))
        .await;
    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(
        body["organization_id"],
        "01980000-0000-7000-8000-000000000001"
    );
}

#[tokio::test]
async fn create_vehicle_requires_create_permission_in_target_org() {
    let (harness, app) = spawn_active_with_auth().await;
    // user without any grants
    let token = harness.sign_token(json!({ "sub": uuid::Uuid::now_v7().to_string() }));
    let resp = reqwest::Client::new()
        .post(format!("{}/api/v1/vehicles", app.address))
        .bearer_auth(&token)
        .json(&vehicle_payload("SCOPE-003", Some(testkit::ROOT_ORG_ID)))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}
