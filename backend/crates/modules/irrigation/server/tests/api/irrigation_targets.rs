use crate::clusters::create_cluster;
use crate::helpers::{
    IrrigationFixtures, create_prepared_sensor, create_tree_with_sensor, spawn_app, tree_target,
};
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn a_kind_that_takes_no_sensors_is_not_accepted() {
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
async fn deleting_a_tree_frees_its_sensor() {
    let app = spawn_app().await;
    let sensor = create_prepared_sensor(&app, "eui-f").await;
    let res = create_tree_with_sensor(&app, &sensor).await;
    assert_eq!(res.status(), 201);
    let tree: serde_json::Value = res.json().await.unwrap();
    app.delete(&format!("/api/v1/trees/{}", tree["id"].as_str().unwrap()))
        .await;

    let body: serde_json::Value = app
        .get(&format!("/api/v1/sensors/{sensor}"))
        .await
        .json()
        .await
        .unwrap();
    assert!(body["target"].is_null());
}

#[tokio::test]
async fn releasing_a_tree_sensor_forgets_the_measured_status() {
    let app = spawn_app().await;
    let sensor = create_prepared_sensor(&app, "eui-g").await;
    let res = create_tree_with_sensor(&app, &sensor).await;
    let tree: serde_json::Value = res.json().await.unwrap();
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

    let tree: serde_json::Value = app
        .get(&format!("/api/v1/trees/{tree_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(tree["watering_status"], "unknown");
}

#[tokio::test]
async fn a_tree_is_not_commentable() {
    let app = spawn_app().await;
    let res = app
        .post_json(
            &format!(
                "/api/v1/targets/irrigation/tree/{}/comments",
                Uuid::now_v7()
            ),
            &json!({ "body": "x" }),
        )
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(
        res.json::<serde_json::Value>().await.unwrap()["code"],
        "target.not_accepted"
    );
}

#[tokio::test]
async fn cluster_comments_are_target_comments() {
    let app = spawn_app().await;
    let cluster = create_cluster(&app).await;
    let res = app
        .post_json(
            &format!("/api/v1/clusters/{cluster}/comments"),
            &json!({ "body": "a" }),
        )
        .await;
    assert_eq!(res.status(), 201);
    let via_target: serde_json::Value = app
        .get(&format!(
            "/api/v1/targets/irrigation/cluster/{cluster}/comments"
        ))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(via_target["data"][0]["body"], "a");
}
