use domain::sensor::SensorId;
use module_kit::error::ServiceError;
use serde_json::json;
use uuid::Uuid;

use crate::helpers::{create_prepared_sensor, spawn_app, thing_target};
use testkit::{
    ROOT_ORG_ID, TestApp, switch_module,
    test_module::{KEY, PLAIN_KIND, THING_KIND},
};

async fn app() -> TestApp {
    let app = spawn_app().await;
    switch_module(&app, KEY, ROOT_ORG_ID, Some(true)).await;
    app
}

async fn thing(app: &TestApp, label: &str) -> Uuid {
    let res = app
        .post_json(
            "/api/v1/test_module/things",
            &json!({ "organization_id": ROOT_ORG_ID, "label": label, "latitude": 54.78, "longitude": 9.43 }),
        )
        .await;
    assert_eq!(res.status(), 201);
    res.json::<serde_json::Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

#[tokio::test]
async fn a_sensor_attaches_to_another_modules_object() {
    let app = app().await;
    let sensor = create_prepared_sensor(&app, "eui-thing-1").await;
    let thing = thing(&app, "Behälter 7").await;

    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &thing_target(thing),
        )
        .await;
    assert_eq!(res.status(), 200);
    let body: serde_json::Value = res.json().await.unwrap();
    assert_eq!(body["target"]["module"], "test_module");
    assert_eq!(body["target_label"], "Behälter 7");
    assert!(body["location"].is_object());
}

#[tokio::test]
async fn one_object_carries_at_most_one_sensor() {
    let app = app().await;
    let thing = thing(&app, "a").await;
    let first = create_prepared_sensor(&app, "eui-a").await;
    let second = create_prepared_sensor(&app, "eui-b").await;
    let target = thing_target(thing);
    assert_eq!(
        app.post_json(&format!("/api/v1/sensors/{first}/activate"), &target)
            .await
            .status(),
        200
    );

    let res = app
        .post_json(&format!("/api/v1/sensors/{second}/activate"), &target)
        .await;
    assert_eq!(res.status(), 409);
    assert_eq!(
        res.json::<serde_json::Value>().await.unwrap()["code"],
        "conflict.target_already_has_sensor"
    );
}

#[tokio::test]
async fn a_sensor_on_one_object_cannot_also_be_linked_to_another() {
    let app = app().await;
    let first = thing(&app, "a").await;
    let second = thing(&app, "b").await;
    let sensor = create_prepared_sensor(&app, "eui-c").await;
    app.post_json(
        &format!("/api/v1/sensors/{sensor}/activate"),
        &thing_target(first),
    )
    .await;

    let err = app
        .state
        .sensor_service
        .attach(
            &SensorId::new(&sensor).unwrap(),
            domain::target::TargetRef::new(KEY, THING_KIND, second).unwrap(),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(err, ServiceError::SensorAlreadyAttached),
        "{err:?}"
    );
    assert_eq!(err.code(), "sensor.already_attached");
}

#[tokio::test]
async fn a_disabled_module_refuses_new_attachments() {
    let app = app().await;
    let thing = thing(&app, "a").await;
    switch_module(&app, KEY, ROOT_ORG_ID, Some(false)).await;
    let sensor = create_prepared_sensor(&app, "eui-d").await;
    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &thing_target(thing),
        )
        .await;
    assert_eq!(res.status(), 403);
    assert_eq!(
        res.json::<serde_json::Value>().await.unwrap()["code"],
        "module.disabled"
    );
}

#[tokio::test]
async fn a_kind_that_takes_no_sensors_is_not_accepted() {
    let app = app().await;
    let sensor = create_prepared_sensor(&app, "eui-e").await;
    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &json!({ "target": { "module": KEY, "kind": PLAIN_KIND, "id": Uuid::now_v7() } }),
        )
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(
        res.json::<serde_json::Value>().await.unwrap()["code"],
        "target.not_accepted"
    );
}

#[tokio::test]
async fn a_comment_lands_on_another_modules_object() {
    let app = app().await;
    let thing = thing(&app, "Behälter 7").await;
    let url = format!("/api/v1/targets/test_module/thing/{thing}/comments");
    let res = app
        .post_json(&url, &json!({ "body": "Deckel klemmt" }))
        .await;
    assert_eq!(res.status(), 201);
    let list: serde_json::Value = app.get(&url).await.json().await.unwrap();
    assert_eq!(list["data"][0]["body"], "Deckel klemmt");
}

#[tokio::test]
async fn a_kind_that_takes_no_comments_is_not_commentable() {
    let app = app().await;
    let res = app
        .post_json(
            &format!(
                "/api/v1/targets/{KEY}/{PLAIN_KIND}/{}/comments",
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
