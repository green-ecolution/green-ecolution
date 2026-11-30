use serde_json::json;

use crate::helpers::{create_thing, spawn_planning};
use testkit::test_module::THING_LOAD;

const ROOT_ORG: &str = "01980000-0000-7000-8000-000000000001";
const TBZ_ORG: &str = "01980000-0000-7000-8000-000000000002";
const SUB_ORG: &str = "01980000-0000-7000-8000-000000000003";

async fn insert_tbz_and_sub_org(app: &testkit::TestApp) {
    sqlx::query!(
        "INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, 'TBZ')",
        uuid::Uuid::parse_str(TBZ_ORG).unwrap(),
        uuid::Uuid::parse_str(ROOT_ORG).unwrap(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        "INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, 'TBZ Unter-Org')",
        uuid::Uuid::parse_str(SUB_ORG).unwrap(),
        uuid::Uuid::parse_str(TBZ_ORG).unwrap(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

async fn create_stop(app: &testkit::TestApp, org: &str) -> String {
    create_thing(app, org.parse().unwrap(), "Scope Plan Stopp")
        .await
        .to_string()
}

async fn create_transporter(app: &testkit::TestApp) -> serde_json::Value {
    let body = json!({
        "number_plate": "FL-GE 300",
        "description": "Sammelwagen",
        "capacities": { THING_LOAD: 5000.0 },
        "model": "MAN TGS",
        "availability": "available",
        "type": "transporter",
        "driving_license": "C",
        "height": 3.2, "width": 2.5, "length": 8.0, "weight": 12000.0
    });
    let resp = app.post_json("/api/v1/vehicles", &body).await;
    assert_eq!(resp.status(), 201);
    resp.json().await.unwrap()
}

fn plan_payload(transporter_id: &str, stop_ids: &[&str], org: &str) -> serde_json::Value {
    json!({
        "date": "2026-05-01T08:00:00Z",
        "description": "Scope Plan",
        "transporter_id": transporter_id,
        "module": "test_module",
        "stops": stop_ids,
        "user_ids": [],
        "organization_id": org,
    })
}

#[tokio::test]
async fn create_plan_over_stop_in_org_subtree_returns_201() {
    let app = spawn_planning().await;
    insert_tbz_and_sub_org(&app).await;

    // the stop lives in the sub-org of TBZ, plan targets TBZ -> subtree is
    // reachable from the plan's org.
    let stop_id = create_stop(&app, SUB_ORG).await;

    let transporter = create_transporter(&app).await;
    let transporter_id = transporter["id"].as_str().unwrap();

    let resp = app
        .post_json(
            "/api/v1/plans",
            &plan_payload(transporter_id, &[&stop_id], TBZ_ORG),
        )
        .await;

    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["organization_id"], TBZ_ORG);
}

#[tokio::test]
async fn create_plan_over_stop_outside_org_subtree_is_unprocessable() {
    let app = spawn_planning().await;
    insert_tbz_and_sub_org(&app).await;

    // the stop lives in TBZ, plan targets the sub-org -> TBZ is an ancestor,
    // not reachable from the plan's org.
    let stop_id = create_stop(&app, TBZ_ORG).await;

    let transporter = create_transporter(&app).await;
    let transporter_id = transporter["id"].as_str().unwrap();

    let resp = app
        .post_json(
            "/api/v1/plans",
            &plan_payload(transporter_id, &[&stop_id], SUB_ORG),
        )
        .await;

    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "organization_mismatch.stops_vs_plan");
}
