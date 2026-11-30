use crate::helpers::{spawn_planning, spawn_planning_with_routing};
use crate::routing::{
    create_named_stop, create_transporter, mock_streamlet, plan_body, streamlet_ok,
};
use testkit::test_module::THING_LOAD;
use wiremock::ResponseTemplate;

#[tokio::test]
async fn itinerary_lists_depot_stop_and_station_in_driving_order() {
    let streamlet = mock_streamlet(ResponseTemplate::new(200).set_body_json(streamlet_ok())).await;
    let app = spawn_planning_with_routing(&streamlet.uri()).await;
    let transporter = create_transporter(&app).await;
    let stop_id = create_named_stop(&app, "Stopp Nord").await;
    let resp = app
        .post_json(
            "/api/v1/plans",
            &plan_body(transporter["id"].as_str().unwrap(), &stop_id),
        )
        .await;
    assert_eq!(resp.status().as_u16(), 201);
    let plan: serde_json::Value = resp.json().await.unwrap();

    let resp = app
        .get(&format!(
            "/api/v1/plans/{}/itinerary",
            plan["id"].as_str().unwrap()
        ))
        .await;

    assert_eq!(resp.status().as_u16(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["module"], "test_module");
    assert_eq!(body["capacity_kind"], THING_LOAD);
    assert_eq!(body["capacity_unit"], "units");
    let entries = body["entries"].as_array().unwrap();
    let kinds: Vec<&str> = entries
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["depot", "station", "stop", "depot"]);
    let indexes: Vec<u64> = entries
        .iter()
        .map(|e| e["index"].as_u64().unwrap())
        .collect();
    assert_eq!(indexes, (0..entries.len() as u64).collect::<Vec<_>>());
    let stop = entries.iter().find(|e| e["kind"] == "stop").unwrap();
    assert_eq!(stop["stop"], stop_id.as_str());
    assert_eq!(stop["name"], "Stopp Nord");
    assert!(stop["lat"].is_number());
    assert!(stop["demand"].as_f64().unwrap() > 0.0);
}

#[tokio::test]
async fn itinerary_is_503_when_routing_is_disabled() {
    let app = spawn_planning().await;
    let resp = app
        .get(&format!("/api/v1/plans/{}/itinerary", uuid::Uuid::now_v7()))
        .await;
    assert_eq!(resp.status().as_u16(), 503);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "feature.routing_disabled");
}

#[tokio::test]
async fn itinerary_of_unknown_plan_is_404() {
    let streamlet = mock_streamlet(ResponseTemplate::new(200).set_body_json(streamlet_ok())).await;
    let app = spawn_planning_with_routing(&streamlet.uri()).await;
    let resp = app
        .get(&format!("/api/v1/plans/{}/itinerary", uuid::Uuid::now_v7()))
        .await;
    assert_eq!(resp.status().as_u16(), 404);
}
