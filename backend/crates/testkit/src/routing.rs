use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::TestApp;

pub async fn put_status(app: &TestApp, id: &str, body: Value) -> reqwest::Response {
    app.put_json(&format!("/api/v1/plans/{id}"), &body).await
}

/// Replays a plan read from the API as a status update, so a test changes only
/// the status and the outcomes.
pub fn update_body(plan: &Value, status: &str, outcomes: Option<Value>) -> Value {
    json!({
        "date": plan["date"],
        "description": plan["description"],
        "transporter_id": plan["transporter"]["id"],
        "stops": plan["stops"],
        "user_ids": [],
        "transporter_capacity_used": true,
        "status": status,
        "cancellation_note": "",
        "outcomes": outcomes
    })
}

pub fn encoded_line() -> String {
    let line = geo_types::LineString::from(vec![(9.4347, 54.7687), (9.4358, 54.7922)]);
    polyline::encode_coordinates(line, 6).unwrap()
}

/// A Streamlet answer for one vehicle that refills once before its stop.
pub fn streamlet_ok() -> Value {
    json!({
        "routes": [{
            "vehicle": 1,
            "stops": [
                {"VehicleStart": 1}, {"Refill": 1}, {"Customer": 1}, {"Depot": 1}
            ],
            "distance": 12500.0,
            "travel_time": 3600.0,
            "wait_time": 0.0,
            "geometry": {"format": "polyline", "value": encoded_line()}
        }],
        "unserved": [],
        "total_distance": 12500.0,
        "total_travel_time": 3600.0
    })
}

/// A Streamlet answer for one vehicle that drives straight to its stop.
pub fn streamlet_ok_without_refill() -> Value {
    json!({
        "routes": [{
            "vehicle": 1,
            "stops": [
                {"VehicleStart": 1}, {"Customer": 1}, {"Depot": 1}
            ],
            "distance": 1000.0,
            "travel_time": 600.0,
            "wait_time": 0.0,
            "geometry": {"format": "polyline", "value": encoded_line()}
        }],
        "unserved": [],
        "total_distance": 1000.0,
        "total_travel_time": 600.0
    })
}

pub async fn mock_streamlet(response: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/solve"))
        .respond_with(response)
        .mount(&server)
        .await;
    server
}
