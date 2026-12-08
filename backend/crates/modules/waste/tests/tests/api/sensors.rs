use module_kit::sensor_parsers::SensorPayloadParser;
use serde_json::{Value, json};
use uuid::Uuid;
use waste_server::sensor_parser::{DISTANCE_MODEL, DistanceSensorParser};

use crate::helpers::{
    bin_body, bin_target, create_distance_sensor, id_of, spawn_app, state, waste_app,
};
use testkit::{ROOT_ORG_ID, TestApp, switch_module};

async fn activate_on_bin(app: &TestApp, sensor: &str, bin: Uuid) -> reqwest::Response {
    app.post_json(
        &format!("/api/v1/sensors/{sensor}/activate"),
        &bin_target(bin),
    )
    .await
}

async fn ingest_distance(app: &TestApp, sensor: &str, centimeters: f64) {
    let model_id: Uuid = sqlx::query_scalar("SELECT id FROM sensor_models WHERE name = $1")
        .bind(DISTANCE_MODEL)
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    let model = app
        .state
        .sensor_service
        .model_by_id(domain::Id::new(model_id))
        .await
        .expect("model loads");
    let ingest = DistanceSensorParser
        .parse(
            &model,
            &json!({ "distance_cm": centimeters, "battery": 3.6 }),
            domain::sensor::SensorId::new(sensor).unwrap(),
        )
        .expect("payload parses");
    app.state
        .sensor_service
        .ingest_reading(ingest)
        .await
        .expect("ingest succeeds");
}

async fn bin_with_depth_100(app: &TestApp) -> Uuid {
    let mut body = bin_body("AB-1");
    body["depth_cm"] = json!(100);
    let res = app.post_json("/api/v1/bins", &body).await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    id_of(&res.json::<Value>().await.unwrap())
}

#[tokio::test]
async fn the_distance_model_is_seeded_with_distance_and_battery() {
    let app = waste_app().await;
    let model_id: Uuid = sqlx::query_scalar("SELECT id FROM sensor_models WHERE name = $1")
        .bind(DISTANCE_MODEL)
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    let body: Value = app
        .get(&format!("/api/v1/sensors/models/{model_id}"))
        .await
        .json()
        .await
        .unwrap();
    let mut abilities: Vec<_> = body["abilities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["ability"].as_str().unwrap().to_owned(),
                a["depth_cm"].as_i64().unwrap(),
            )
        })
        .collect();
    abilities.sort();
    assert_eq!(
        abilities,
        [("battery".to_owned(), 0), ("distance".to_owned(), 0)]
    );
}

#[tokio::test]
async fn a_reading_sets_the_fill_level_of_the_attached_bin() {
    let app = waste_app().await;
    let bin = bin_with_depth_100(&app).await;
    let sensor = create_distance_sensor(&app, "eui-bin-1").await;
    assert_eq!(activate_on_bin(&app, &sensor, bin).await.status(), 200);

    ingest_distance(&app, &sensor, 20.0).await;

    let state = state(&app.db_pool, bin).await;
    assert_eq!(state.fill_fraction, Some(0.8));
    assert!(state.fill_measured_at.is_some());
}

/// The state is current the moment a tenant switches waste on.
#[tokio::test]
async fn a_reading_is_recorded_while_waste_is_off() {
    let app = spawn_app().await;
    switch_module(&app, "bins", ROOT_ORG_ID, Some(true)).await;
    let bin = bin_with_depth_100(&app).await;
    let sensor = create_distance_sensor(&app, "eui-bin-off").await;
    assert_eq!(activate_on_bin(&app, &sensor, bin).await.status(), 200);

    ingest_distance(&app, &sensor, 20.0).await;

    assert_eq!(state(&app.db_pool, bin).await.fill_fraction, Some(0.8));
}
