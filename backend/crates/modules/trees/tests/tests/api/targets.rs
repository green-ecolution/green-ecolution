use crate::helpers::{create_prepared_sensor, spawn_app};
use crate::trees::create_tree_with_sensor;
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn deleting_a_tree_frees_its_sensor() {
    let app = spawn_app().await;
    let sensor = create_prepared_sensor(&app, "eui-f").await;
    let tree = create_tree_with_sensor(&app, &sensor).await;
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
async fn a_tree_is_not_commentable() {
    let app = spawn_app().await;
    let res = app
        .post_json(
            &format!("/api/v1/targets/trees/tree/{}/comments", Uuid::now_v7()),
            &json!({ "body": "x" }),
        )
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(
        res.json::<serde_json::Value>().await.unwrap()["code"],
        "target.not_accepted"
    );
}
