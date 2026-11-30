use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_partial_json, method, path},
};

use crate::helpers::{planning, spawn_planning};
use crate::routing::{
    create_named_stop, create_transporter, mock_streamlet, plan_body, streamlet_ok,
};
use testkit::TestApp;
use testkit::test_module::THING_LOAD;

async fn routed_plan(valhalla: &MockServer) -> (TestApp, String, MockServer) {
    let streamlet = mock_streamlet(ResponseTemplate::new(200).set_body_json(streamlet_ok())).await;
    let app = planning()
        .routing(&streamlet.uri())
        .station_kinds(&[THING_LOAD])
        .valhalla(&valhalla.uri())
        .spawn()
        .await;
    let transporter = create_transporter(&app).await;
    let stop = create_named_stop(&app, "Nav").await;
    let plan: serde_json::Value = app
        .post_json(
            "/api/v1/plans",
            &plan_body(transporter["id"].as_str().unwrap(), &stop),
        )
        .await
        .json()
        .await
        .unwrap();
    (app, plan["id"].as_str().unwrap().to_owned(), streamlet)
}

#[tokio::test]
async fn navigation_passes_the_valhalla_answer_through() {
    let valhalla = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/route"))
        .and(body_partial_json(
            json!({ "format": "osrm", "costing": "truck" }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"code":"Ok","routes":[]}"#))
        .mount(&valhalla)
        .await;
    let (app, plan, _streamlet) = routed_plan(&valhalla).await;

    let resp = app
        .post_json(
            &format!("/api/v1/plans/{plan}/navigation"),
            &json!({ "lat": 54.79, "lon": 9.43, "heading": 90.0, "remaining": [1] }),
        )
        .await;

    assert_eq!(resp.status().as_u16(), 200);
    assert_eq!(resp.text().await.unwrap(), r#"{"code":"Ok","routes":[]}"#);
}

#[tokio::test]
async fn out_of_range_index_is_400() {
    let valhalla = MockServer::start().await;
    let (app, plan, _streamlet) = routed_plan(&valhalla).await;
    let resp = app
        .post_json(
            &format!("/api/v1/plans/{plan}/navigation"),
            &json!({ "lat": 54.79, "lon": 9.43, "remaining": [999] }),
        )
        .await;
    assert_eq!(resp.status().as_u16(), 400);
}

#[tokio::test]
async fn a_second_call_within_two_seconds_is_429() {
    let valhalla = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/route"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{}"))
        .mount(&valhalla)
        .await;
    let (app, plan, _streamlet) = routed_plan(&valhalla).await;
    let body = json!({ "lat": 54.79, "lon": 9.43, "remaining": [1] });
    let url = format!("/api/v1/plans/{plan}/navigation");
    assert_eq!(app.post_json(&url, &body).await.status().as_u16(), 200);
    let second = app.post_json(&url, &body).await;
    assert_eq!(second.status().as_u16(), 429);
    assert_eq!(
        second.json::<serde_json::Value>().await.unwrap()["code"],
        "routing.too_many_requests"
    );
}

#[tokio::test]
async fn valhalla_down_is_502() {
    let valhalla = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/route"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&valhalla)
        .await;
    let (app, plan, _streamlet) = routed_plan(&valhalla).await;
    let resp = app
        .post_json(
            &format!("/api/v1/plans/{plan}/navigation"),
            &json!({ "lat": 54.79, "lon": 9.43, "remaining": [1] }),
        )
        .await;
    assert_eq!(resp.status().as_u16(), 502);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["code"],
        "routing.unavailable"
    );
}

#[tokio::test]
async fn navigation_is_503_while_routing_is_disabled() {
    let app = spawn_planning().await;
    let resp = app
        .post_json(
            &format!("/api/v1/plans/{}/navigation", uuid::Uuid::now_v7()),
            &json!({ "lat": 54.79, "lon": 9.43, "remaining": [1] }),
        )
        .await;
    assert_eq!(resp.status().as_u16(), 503);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["code"],
        "feature.routing_disabled"
    );
}
