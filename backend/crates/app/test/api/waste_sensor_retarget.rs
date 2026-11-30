use serde_json::{Value, json};
use testkit::{ROOT_ORG_ID, TestApp};
use uuid::Uuid;

use crate::{
    helpers::IrrigationFixtures, helpers::spawn_app, module_host::switch,
    sensor_relink::insert_tree, sensors::tree_target,
};

async fn create_bin(app: &TestApp) -> Uuid {
    let res = app
        .post_json(
            "/api/v1/waste-bins",
            &json!({
                "number": "AB-1",
                "latitude": 54.79,
                "longitude": 9.44,
                "volume_liters": 1100.0,
                "depth_cm": 120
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

async fn create_distance_sensor(app: &TestApp, id: &str) {
    let model_id: Uuid =
        sqlx::query_scalar("SELECT id FROM sensor_models WHERE name = 'GE Distance (simuliert)'")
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
}

fn bin_target(id: Uuid) -> Value {
    json!({ "target": { "module": "waste", "kind": "bin", "id": id.to_string() } })
}

#[tokio::test]
async fn a_sensor_on_a_tree_is_refused_by_activate_and_moves_by_retarget() {
    let app = spawn_app().await;
    assert_eq!(
        switch(&app, "waste", ROOT_ORG_ID, Some(true))
            .await
            .status(),
        200
    );
    let tree = insert_tree(&app, "T-W-1").await;
    let bin = create_bin(&app).await;
    create_distance_sensor(&app, "eui-both").await;
    let sensor = "eui-both";

    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &tree_target(tree),
        )
        .await;
    assert_eq!(res.status(), 200);

    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &bin_target(bin),
        )
        .await;
    assert_eq!(res.status(), 409);
    assert_eq!(
        res.json::<Value>().await.unwrap()["code"],
        "conflict.sensor_already_activated"
    );
    assert_eq!(app.sensor_of_tree(tree).await.as_deref(), Some(sensor));

    let res = app
        .put_json(
            &format!("/api/v1/sensors/{sensor}/target"),
            &bin_target(bin),
        )
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    assert_eq!(app.sensor_of_tree(tree).await, None);
    let got: Value = app
        .get(&format!("/api/v1/waste-bins/{bin}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(got["sensor_id"], sensor);
}
