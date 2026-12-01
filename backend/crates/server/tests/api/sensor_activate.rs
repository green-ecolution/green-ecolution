use crate::helpers::{create_prepared_sensor, insert_thing, spawn_active, thing_target};
use testkit::{ROOT_ORG_ID, TestApp};
use uuid::Uuid;

async fn insert_target(app: &TestApp, label: &str) -> Uuid {
    insert_thing(app, ROOT_ORG_ID, label).await
}

#[tokio::test]
async fn activate_happy_path_returns_200_with_location_and_target() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-act-1").await;
    let thing = insert_target(&app, "T-ACT-1").await;

    let r = app
        .post_json("/api/v1/sensors/eui-act-1/activate", &thing_target(thing))
        .await;
    assert_eq!(r.status().as_u16(), 200);
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["status"], "offline");
    assert_eq!(body["target"]["id"], thing.to_string());
    assert_eq!(body["target_label"], "T-ACT-1");
    assert!(body["location"]["latitude"].as_f64().is_some());
    assert!(body["location"]["longitude"].as_f64().is_some());
}

#[tokio::test]
async fn activate_idempotent_same_target_returns_200() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-act-2").await;
    let thing = insert_target(&app, "T-ACT-2").await;

    let r1 = app
        .post_json("/api/v1/sensors/eui-act-2/activate", &thing_target(thing))
        .await;
    assert_eq!(r1.status().as_u16(), 200);

    let r2 = app
        .post_json("/api/v1/sensors/eui-act-2/activate", &thing_target(thing))
        .await;
    assert_eq!(r2.status().as_u16(), 200);
}

#[tokio::test]
async fn activate_already_active_other_target_returns_409() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-act-3").await;
    let thing_a = insert_target(&app, "T-ACT-3A").await;
    let thing_b = insert_target(&app, "T-ACT-3B").await;

    let r1 = app
        .post_json("/api/v1/sensors/eui-act-3/activate", &thing_target(thing_a))
        .await;
    assert_eq!(r1.status().as_u16(), 200);

    let r2 = app
        .post_json("/api/v1/sensors/eui-act-3/activate", &thing_target(thing_b))
        .await;
    assert_eq!(r2.status().as_u16(), 409);
    let body: serde_json::Value = r2.json().await.unwrap();
    assert_eq!(body["code"], "conflict.sensor_already_activated");
}

#[tokio::test]
async fn activate_target_already_has_sensor_returns_409() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-act-4").await;
    create_prepared_sensor(&app, "eui-act-5").await;
    let thing = insert_target(&app, "T-ACT-4").await;

    let r1 = app
        .post_json("/api/v1/sensors/eui-act-4/activate", &thing_target(thing))
        .await;
    assert_eq!(r1.status().as_u16(), 200);

    let r2 = app
        .post_json("/api/v1/sensors/eui-act-5/activate", &thing_target(thing))
        .await;
    assert_eq!(r2.status().as_u16(), 409);
    let body: serde_json::Value = r2.json().await.unwrap();
    assert_eq!(body["code"], "conflict.target_already_has_sensor");
}

#[tokio::test]
async fn activate_unknown_sensor_returns_404() {
    let app = spawn_active().await;
    let thing = insert_target(&app, "T-ACT-NS").await;

    let r = app
        .post_json("/api/v1/sensors/eui-nope/activate", &thing_target(thing))
        .await;
    assert_eq!(r.status().as_u16(), 404);
}

#[tokio::test]
async fn activate_unknown_target_returns_404() {
    let app = spawn_active().await;
    create_prepared_sensor(&app, "eui-act-6").await;

    let r = app
        .post_json(
            "/api/v1/sensors/eui-act-6/activate",
            &thing_target(Uuid::now_v7()),
        )
        .await;
    assert_eq!(r.status().as_u16(), 404);
}
