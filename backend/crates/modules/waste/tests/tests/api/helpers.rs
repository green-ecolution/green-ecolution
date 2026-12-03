use serde_json::json;
use testkit::{TestApp, TestAppBuilder};
use uuid::Uuid;
use waste_server::{WasteModule, sensor_parser::DISTANCE_MODEL};

pub fn modules() -> Vec<Box<dyn module_kit::module::Module>> {
    vec![Box::new(WasteModule)]
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(modules()).spawn().await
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
