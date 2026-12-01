use crate::helpers::{create_prepared_sensor, insert_thing, spawn_active, thing_target};
use testkit::{ROOT_ORG_ID, TestApp};
use uuid::Uuid;

async fn insert_target(app: &TestApp, label: &str) -> Uuid {
    insert_thing(app, ROOT_ORG_ID, label).await
}

async fn activate(app: &TestApp, sensor_id: &str, thing: Uuid) {
    let r = app
        .post_json(
            &format!("/api/v1/sensors/{sensor_id}/activate"),
            &thing_target(thing),
        )
        .await;
    assert_eq!(r.status().as_u16(), 200, "expected activate to succeed");
}

#[tokio::test]
async fn reassign_moves_sensor_to_new_target() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-rel-1").await;
    let thing_a = insert_target(&app, "T-REL-A").await;
    let thing_b = insert_target(&app, "T-REL-B").await;
    activate(&app, "eui-rel-1", thing_a).await;

    let r = app
        .put_json("/api/v1/sensors/eui-rel-1/target", &thing_target(thing_b))
        .await;
    assert_eq!(r.status().as_u16(), 200);
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["target"]["id"], thing_b.to_string());

    let sensor: serde_json::Value = app
        .get("/api/v1/sensors/eui-rel-1")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(sensor["target"]["id"], thing_b.to_string());
    let attached: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sensor_attachments WHERE sensor_id = 'eui-rel-1' AND target_id = $1",
    )
    .bind(thing_b)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(attached, 1);
}

#[tokio::test]
async fn reassign_to_target_with_other_sensor_conflicts() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-rel-2a").await;
    create_prepared_sensor(&app, "eui-rel-2b").await;
    let thing_a = insert_target(&app, "T-REL-2A").await;
    let thing_b = insert_target(&app, "T-REL-2B").await;
    activate(&app, "eui-rel-2a", thing_a).await;
    activate(&app, "eui-rel-2b", thing_b).await;

    let r = app
        .put_json("/api/v1/sensors/eui-rel-2a/target", &thing_target(thing_b))
        .await;
    assert_eq!(r.status().as_u16(), 409);
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["code"], "conflict.target_already_has_sensor");
}

#[tokio::test]
async fn reassign_on_prepared_sensor_conflicts() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-rel-5").await;
    let target = insert_target(&app, "T-REL-5").await;

    let r = app
        .put_json("/api/v1/sensors/eui-rel-5/target", &thing_target(target))
        .await;
    assert_eq!(r.status().as_u16(), 409);
}

#[tokio::test]
async fn remove_target_resets_sensor_to_prepared() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-rel-3").await;
    let target = insert_target(&app, "T-REL-3").await;
    activate(&app, "eui-rel-3", target).await;

    let r = app.delete("/api/v1/sensors/eui-rel-3/target").await;
    assert_eq!(r.status().as_u16(), 200);
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["status"], "prepared");
    assert!(body["target"].is_null());

    let attached: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sensor_attachments WHERE sensor_id = 'eui-rel-3'")
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(attached, 0);
}

#[tokio::test]
async fn remove_target_on_prepared_sensor_is_idempotent() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-rel-4").await;

    let r = app.delete("/api/v1/sensors/eui-rel-4/target").await;
    assert_eq!(r.status().as_u16(), 200);
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["status"], "prepared");
}
