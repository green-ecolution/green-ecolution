use serde_json::{Value, json};

use crate::{
    bins::{bin_target, bins_app, create_bin},
    helpers::create_distance_sensor,
};
use testkit::TestApp;

async fn activate_on_bin(app: &TestApp, sensor: &str, bin: &str) -> reqwest::Response {
    app.post_json(
        &format!("/api/v1/sensors/{sensor}/activate"),
        &bin_target(bin),
    )
    .await
}

#[tokio::test]
async fn a_sensor_attached_to_a_bin_shows_on_the_bin() {
    let app = bins_app().await;
    let bin = create_bin(&app, "AB-1").await;
    let bin = bin["id"].as_str().unwrap();
    let sensor = create_distance_sensor(&app, "eui-bin-1").await;
    assert_eq!(activate_on_bin(&app, &sensor, bin).await.status(), 200);

    let got: Value = app
        .get(&format!("/api/v1/bins/{bin}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(got["sensor_id"], sensor);
}

#[tokio::test]
async fn a_bin_takes_only_one_sensor() {
    let app = bins_app().await;
    let bin = create_bin(&app, "AB-1").await;
    let bin = bin["id"].as_str().unwrap();
    let first = create_distance_sensor(&app, "eui-bin-a").await;
    let second = create_distance_sensor(&app, "eui-bin-b").await;
    assert_eq!(activate_on_bin(&app, &first, bin).await.status(), 200);

    let res = activate_on_bin(&app, &second, bin).await;
    assert_eq!(res.status(), 409);
    assert_eq!(
        res.json::<Value>().await.unwrap()["code"],
        "conflict.target_already_has_sensor"
    );
}

#[tokio::test]
async fn a_bin_comment_goes_through_the_core_target_route() {
    let app = bins_app().await;
    let bin = create_bin(&app, "AB-1").await;
    let bin = bin["id"].as_str().unwrap();
    let res = app
        .post_json(
            &format!("/api/v1/targets/bins/bin/{bin}/comments"),
            &json!({ "body": "Deckel klemmt" }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
}
