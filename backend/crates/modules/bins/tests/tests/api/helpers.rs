use serde_json::json;
use testkit::{TestApp, TestAppBuilder};
use uuid::Uuid;
use waste_server::sensor_parser::DISTANCE_MODEL;

/// Waste is registered for what these tests exercise across modules: its
/// migration seeds the distance sensor model they attach to bins, and its
/// participant takes bins out of collection tours on delete. Bins alone: `standalone`.
pub fn modules() -> Vec<Box<dyn module_kit::module::Module>> {
    vec![
        Box::new(bins_server::BinsModule),
        Box::new(waste_server::WasteModule),
    ]
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(modules()).spawn().await
}

pub async fn create_distance_sensor(app: &TestApp, id: &str) -> String {
    create_distance_sensor_in(app, id, None).await
}

pub async fn create_distance_sensor_in(app: &TestApp, id: &str, org: Option<Uuid>) -> String {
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
                "organization_id": org,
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
