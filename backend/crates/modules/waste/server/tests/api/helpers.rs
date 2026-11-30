use serde_json::{Value, json};
use testkit::{TestApp, TestAppBuilder};
use uuid::Uuid;
use waste_server::{WasteModule, sensor_parser::DISTANCE_MODEL};

pub fn modules() -> Vec<Box<dyn server::module::Module>> {
    vec![Box::new(WasteModule)]
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(modules()).spawn().await
}

pub async fn switch(
    app: &TestApp,
    module: &str,
    org: Uuid,
    enabled: Option<bool>,
) -> reqwest::Response {
    app.put_json(
        &format!("/api/v1/organizations/{org}/modules"),
        &json!({ "modules": { module: enabled } }),
    )
    .await
}

pub async fn child_org(app: &TestApp, name: &str, parent: Uuid) -> Uuid {
    let created: Value = app
        .post_json(
            "/api/v1/organizations",
            &json!({ "name": name, "parent_id": parent.to_string() }),
        )
        .await
        .json()
        .await
        .unwrap();
    Uuid::parse_str(created["id"].as_str().unwrap()).unwrap()
}

pub async fn create_vehicle_with(app: &TestApp, capacities: Value) -> Uuid {
    let plate = format!("FL-{}", &Uuid::now_v7().simple().to_string()[..8]);
    let res = app
        .post_json(
            "/api/v1/vehicles",
            &json!({
                "number_plate": plate,
                "description": "",
                "capacities": capacities,
                "type": "transporter",
                "model": "X",
                "availability": "available",
                "driving_license": "B",
                "height": 2.0, "width": 2.0, "length": 5.0, "weight": 3.5
            }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

pub async fn create_distance_sensor(app: &TestApp, id: &str) -> String {
    let model_id: Uuid = sqlx::query_scalar("SELECT id FROM sensor_models WHERE name = $1")
        .bind(DISTANCE_MODEL)
        .fetch_one(&app.db_pool)
        .await
        .expect("the waste migration creates the model");
    let res = app
        .post_json(
            "/api/v1/sensors",
            &json!({
                "id": id,
                "sensor_type": "lorawan",
                "model_id": model_id,
                "lorawan": {
                    "serial_number": "SN",
                    "dev_eui": "a81758fffe0c3b52",
                    "app_eui": "70b3d57ed00abcd1",
                    "app_key": "00112233445566778899aabbccddeeff"
                }
            }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    id.to_owned()
}

pub async fn put_status(app: &TestApp, id: &str, body: Value) -> reqwest::Response {
    app.put_json(&format!("/api/v1/plans/{id}"), &body).await
}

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

fn encoded_line() -> String {
    let line = geo_types::LineString::from(vec![(9.4347, 54.7687), (9.4358, 54.7922)]);
    polyline::encode_coordinates(line, 6).unwrap()
}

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
