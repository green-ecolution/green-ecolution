use crate::helpers::{NewTree, TreeFixtures, insert_tree, spawn_app};
use testkit::TestApp;

async fn insert_sensor(app: &testkit::TestApp, id: &str) {
    let model_id = app.ecodrizzler_model_id().await;
    insert_sensor_with_model(app, id, model_id).await;
}

async fn insert_sensor_with_model(app: &testkit::TestApp, id: &str, model_id: uuid::Uuid) {
    sqlx::query!(
        r#"INSERT INTO sensors (id, activated_at, type, model_id, organization_id)
        VALUES ($1, NOW(), 'lorawan', $2, '01980000-0000-7000-8000-000000000001')"#,
        id,
        model_id,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO sensor_lorawan (id, serial_number, dev_eui, app_eui, app_key)
        VALUES ($1, '', '', '', '')"#,
        id,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

// The sensor list reports this spot as the tree target's location.
fn sensor_tree(number: &str) -> NewTree<'_> {
    NewTree::numbered(number).at(53.55, 9.99)
}

async fn link_sensor_to_new_tree(app: &TestApp, sensor_id: &str) {
    let tree_id = insert_tree(app, sensor_tree(&format!("T-{sensor_id}"))).await;
    app.attach_sensor_to_tree(sensor_id, tree_id).await;
}

async fn insert_reading(app: &testkit::TestApp, sensor_id: &str, data: serde_json::Value) {
    sqlx::query!(
        r#"INSERT INTO sensor_data (id, sensor_id, data) VALUES ($1, $2, $3)"#,
        uuid::Uuid::now_v7(),
        sensor_id,
        data,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn list_trees_embeds_sensor_latest_reading() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-tree-data").await;
    let tree_id = insert_tree(&app, sensor_tree("T-DATA")).await;
    app.attach_sensor_to_tree("sensor-tree-data", tree_id).await;
    insert_reading(
        &app,
        "sensor-tree-data",
        serde_json::json!({"temperature": 19.1}),
    )
    .await;

    // The tree list endpoint batch-resolves embedded sensors via view_by_ids.
    let response = app.get("/api/v1/trees").await;
    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.unwrap();
    let tree = &body["data"][0];
    let latest = &tree["sensor"]["latest_data"];
    assert!(
        !latest.is_null(),
        "latest_data should be embedded via view_by_ids, got: {}",
        tree["sensor"]
    );
    assert_eq!(latest["data"]["temperature"], 19.1);
}

#[tokio::test]
async fn a_tree_sensor_is_labelled_with_the_tree_number() {
    let app = spawn_app().await;
    insert_sensor(&app, "eui-000000000000000a").await;
    insert_sensor(&app, "eui-000000000000000b").await;
    link_sensor_to_new_tree(&app, "eui-000000000000000a").await;
    link_sensor_to_new_tree(&app, "eui-000000000000000b").await;

    let body: serde_json::Value = app.get("/api/v1/sensors").await.json().await.unwrap();
    let sensors = body["data"].as_array().unwrap();

    let first = &sensors[0];
    assert_eq!(first["id"], "eui-000000000000000a");
    assert_eq!(first["target"]["module"], "trees");
    assert_eq!(first["target"]["kind"], "tree");
    assert_eq!(first["target_label"], "T-eui-000000000000000a");
    assert_eq!(first["location"]["latitude"], 53.55);

    let second = &sensors[1];
    assert_eq!(second["id"], "eui-000000000000000b");
    assert_eq!(second["target_label"], "T-eui-000000000000000b");
}
