use crate::helpers::{IrrigationFixtures, create_prepared_sensor, spawn_app, tree_target};
use serde_json::json;
use testkit::TestApp;
use uuid::Uuid;

/// Creates a tree through the API and attaches `sensor_id` to it.
async fn create_tree_with_sensor(app: &TestApp, sensor_id: &str) -> serde_json::Value {
    let body = json!({
        "species": "Eiche",
        "number": format!("T-{sensor_id}"),
        "planting_year": 2020,
        "latitude": 53.56,
        "longitude": 9.98,
        "description": "Testbaum"
    });
    let response = app.post_json("/api/v1/trees", &body).await;
    assert_eq!(response.status().as_u16(), 201);
    let tree: serde_json::Value = response.json().await.unwrap();
    let tree_id = Uuid::parse_str(tree["id"].as_str().unwrap()).unwrap();
    app.attach_sensor_to_tree(sensor_id, tree_id).await;
    tree
}

#[tokio::test]
async fn a_cluster_takes_no_sensors() {
    let app = spawn_app().await;
    let sensor = create_prepared_sensor(&app, "eui-e").await;
    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &json!({ "target": { "module": "irrigation", "kind": "cluster", "id": Uuid::now_v7() } }),
        )
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(
        res.json::<serde_json::Value>().await.unwrap()["code"],
        "target.not_accepted"
    );
}

#[tokio::test]
async fn releasing_a_tree_sensor_forgets_the_measured_status() {
    let app = spawn_app().await;
    let sensor = create_prepared_sensor(&app, "eui-g").await;
    let tree = create_tree_with_sensor(&app, &sensor).await;
    let tree_id = tree["id"].as_str().unwrap();
    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &tree_target(tree_id),
        )
        .await;
    assert_eq!(res.status(), 200);
    app.set_watering_status(tree_id, "good").await;

    let res = app
        .delete(&format!("/api/v1/sensors/{sensor}/target"))
        .await;
    assert_eq!(res.status(), 200);

    let tree = crate::helpers::tree_state(&app, tree_id).await;
    assert_eq!(tree["watering_status"], "unknown");
}
