use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use testkit::{ROOT_ORG_ID, TestApp, TestAppBuilder, switch_module};
use uuid::Uuid;
use waste_server::{WasteModule, sensor_parser::DISTANCE_MODEL};

pub const KEY: &str = "waste";

pub fn modules() -> Vec<Box<dyn module_kit::module::Module>> {
    vec![Box::new(bins_server::BinsModule), Box::new(WasteModule)]
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(modules()).spawn().await
}

/// Waste switched on at the root, which makes the bins it builds on active there too.
pub async fn waste_app() -> TestApp {
    let app = spawn_app().await;
    switch_module(&app, KEY, ROOT_ORG_ID, Some(true)).await;
    app
}

pub fn bin_body(number: &str) -> Value {
    json!({
        "number": number,
        "latitude": 54.79,
        "longitude": 9.44,
        "volume_liters": 1100.0,
        "depth_cm": 120
    })
}

pub async fn create_bin(app: &TestApp, number: &str) -> Value {
    let res = app.post_json("/api/v1/bins", &bin_body(number)).await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    res.json().await.unwrap()
}

pub fn bin_target(id: impl std::fmt::Display) -> Value {
    json!({ "target": { "module": "bins", "kind": "bin", "id": id.to_string() } })
}

pub fn id_of(bin: &Value) -> Uuid {
    bin["id"].as_str().unwrap().parse().unwrap()
}

pub async fn set_fill(
    app: &TestApp,
    id: Uuid,
    fraction: Option<f64>,
    measured_hours_ago: Option<i64>,
    emptied_hours_ago: Option<i64>,
) {
    sqlx::query(
        "INSERT INTO waste_bin_states (bin_id, fill_fraction, fill_measured_at, last_emptied_at)
         VALUES ($1, $2, now() - make_interval(hours => $3::int), now() - make_interval(hours => $4::int))
         ON CONFLICT (bin_id) DO UPDATE SET
            fill_fraction = EXCLUDED.fill_fraction,
            fill_measured_at = EXCLUDED.fill_measured_at,
            last_emptied_at = EXCLUDED.last_emptied_at",
    )
    .bind(id)
    .bind(fraction)
    .bind(measured_hours_ago.map(|h| h as i32))
    .bind(emptied_hours_ago.map(|h| h as i32))
    .execute(&app.db_pool)
    .await
    .unwrap();
}

#[derive(Debug, Default, PartialEq, sqlx::FromRow)]
pub struct State {
    pub fill_fraction: Option<f64>,
    pub fill_measured_at: Option<DateTime<Utc>>,
    pub last_emptied_at: Option<DateTime<Utc>>,
}

/// A bin without a state row reads as the empty state.
pub async fn state(pool: &PgPool, bin: Uuid) -> State {
    sqlx::query_as::<_, State>(
        "SELECT fill_fraction, fill_measured_at, last_emptied_at
         FROM waste_bin_states WHERE bin_id = $1",
    )
    .bind(bin)
    .fetch_optional(pool)
    .await
    .unwrap()
    .unwrap_or_default()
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

pub async fn insert_bin(app: &TestApp, number: &str, org: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO bins (id, number, latitude, longitude, geometry, volume_liters, depth_cm, organization_id)
         VALUES ($1, $2, 54.79, 9.44, ST_SetSRID(ST_MakePoint(9.44, 54.79), 4326), 1100, 120, $3)",
    )
    .bind(id)
    .bind(number)
    .bind(org)
    .execute(&app.db_pool)
    .await
    .unwrap();
    id
}
