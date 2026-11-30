use crate::helpers::{insert_thing, spawn_app, spawn_bare};
use testkit::{
    ROOT_ORG_ID,
    test_module::{KEY, THING_KIND},
};

fn thing_count(body: &serde_json::Value) -> Option<i64> {
    body["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["module"] == KEY && m["kind"] == THING_KIND)
        .map(|m| m["count"].as_i64().unwrap())
}

#[tokio::test]
async fn statistics_returns_zero_for_empty_database() {
    let app = spawn_app().await;

    let body: serde_json::Value = app
        .get("/api/v1/info/statistics")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(body["sensorCount"], 0);
    assert_eq!(body["vehicleCount"], 0);
    assert_eq!(body["planCount"], 0);
    assert_eq!(thing_count(&body), Some(0));
}

#[tokio::test]
async fn statistics_report_the_module_counts() {
    let app = spawn_app().await;
    insert_thing(&app, ROOT_ORG_ID, "Eins").await;
    insert_thing(&app, ROOT_ORG_ID, "Zwei").await;

    let body: serde_json::Value = app
        .get("/api/v1/info/statistics")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(thing_count(&body), Some(2));
}

#[tokio::test]
async fn statistics_without_modules_list_only_core_counts() {
    let app = spawn_bare().await;

    let body: serde_json::Value = app
        .get("/api/v1/info/statistics")
        .await
        .json()
        .await
        .unwrap();

    assert!(body["modules"].as_array().unwrap().is_empty());
    assert_eq!(body["sensorCount"], 0);
    assert_eq!(body["vehicleCount"], 0);
    assert_eq!(body["planCount"], 0);
}
