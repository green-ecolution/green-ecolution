use crate::helpers::{
    attach_sensor_to_thing, insert_sensor_with_model, insert_thing, level_model_id, probe_model_id,
    spawn_active, spawn_app,
};
use testkit::{ROOT_ORG_ID, TestApp};

async fn insert_sensor(app: &TestApp, id: &str) {
    let model_id = probe_model_id(app).await;
    insert_sensor_with_model(app, id, model_id, true).await;
}

async fn link_sensor_to_new_thing(app: &TestApp, sensor_id: &str, label: &str) -> uuid::Uuid {
    let thing = insert_thing(app, ROOT_ORG_ID, label).await;
    attach_sensor_to_thing(app, sensor_id, thing).await;
    thing
}

async fn list_ids(app: &TestApp, query: &str) -> Vec<String> {
    let body: serde_json::Value = app
        .get(&format!("/api/v1/sensors?{query}"))
        .await
        .json()
        .await
        .unwrap();
    body["data"]
        .as_array()
        .expect("list response carries a data array")
        .iter()
        .map(|s| s["id"].as_str().unwrap().to_owned())
        .collect()
}

async fn insert_reading(app: &TestApp, sensor_id: &str, data: serde_json::Value) {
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

async fn insert_reading_at(
    app: &TestApp,
    sensor_id: &str,
    data: serde_json::Value,
    updated_at: chrono::NaiveDateTime,
) {
    sqlx::query!(
        r#"INSERT INTO sensor_data (id, sensor_id, data, updated_at) VALUES ($1, $2, $3, $4)"#,
        uuid::Uuid::now_v7(),
        sensor_id,
        data,
        updated_at,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn list_sensors_returns_200() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/sensors").await;

    assert_eq!(response.status().as_u16(), 200);
}

#[tokio::test]
async fn list_sensors_returns_empty_list() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/sensors").await;
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["data"].as_array().unwrap().len(), 0);
    assert_eq!(body["pagination"]["total_records"], 0);
}

#[tokio::test]
async fn get_sensors_returns_404_for_nonexistent_id() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/sensors/nonexistent").await;

    assert_eq!(response.status().as_u16(), 404);
}

#[tokio::test]
async fn list_sensors_returns_inserted_sensors() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-001").await;
    insert_sensor(&app, "sensor-002").await;

    let response = app.get("/api/v1/sensors").await;
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["data"].as_array().unwrap().len(), 2);
    assert_eq!(body["pagination"]["total_records"], 2);
}

#[tokio::test]
async fn get_sensor_returns_full_response() {
    let app = spawn_app().await;

    let model_id = probe_model_id(&app).await;
    insert_sensor(&app, "sensor-100").await;

    let response = app.get("/api/v1/sensors/sensor-100").await;

    assert_eq!(response.status().as_u16(), 200);

    let sensor: serde_json::Value = response.json().await.unwrap();
    assert_eq!(sensor["id"], "sensor-100");
    assert_eq!(sensor["status"], "offline");
    assert_eq!(sensor["sensor_type"], "lorawan");
    assert_eq!(sensor["model"]["id"], model_id.to_string());
    let abilities = sensor["model"]["abilities"].as_array().unwrap();
    assert_eq!(abilities.len(), 2);
    let mut depths: Vec<i64> = abilities
        .iter()
        .filter(|a| a["ability"] == "test_level")
        .map(|a| a["depth_cm"].as_i64().unwrap())
        .collect();
    depths.sort_unstable();
    assert_eq!(depths, vec![40, 80]);
    assert!(abilities.iter().all(|a| a["unit"] == "centimeter"));
    // Not attached → location / target are omitted.
    assert!(sensor.get("location").is_none_or(|c| c.is_null()));
    assert!(sensor.get("target").is_none_or(|c| c.is_null()));
}

#[tokio::test]
async fn delete_sensor_returns_204() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-del").await;

    let response = app.delete("/api/v1/sensors/sensor-del").await;
    assert_eq!(response.status().as_u16(), 204);

    let get_resp = app.get("/api/v1/sensors/sensor-del").await;
    assert_eq!(get_resp.status().as_u16(), 404);
}

#[tokio::test]
async fn list_sensor_data_returns_empty_for_sensor_without_data() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-nodata").await;

    let response = app.get("/api/v1/sensors/sensor-nodata/data").await;

    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
    assert_eq!(body["pagination"]["total_records"], 0);
}

#[tokio::test]
async fn list_sensor_data_returns_inserted_data() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-data").await;

    sqlx::query!(
        r#"INSERT INTO sensor_data (id, sensor_id, data) VALUES ($1, $2, $3)"#,
        uuid::Uuid::now_v7(),
        "sensor-data",
        serde_json::json!({"temperature": 22.5})
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    let response = app.get("/api/v1/sensors/sensor-data/data").await;

    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"][0]["data"]["temperature"], 22.5);
    assert_eq!(body["pagination"]["total_records"], 1);
}

#[tokio::test]
async fn list_sensor_data_respects_pagination() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-001").await;
    for i in 0..3 {
        insert_reading(
            &app,
            "sensor-001",
            serde_json::json!({ "battery": 3.6, "n": i }),
        )
        .await;
    }

    let response = app
        .get("/api/v1/sensors/sensor-001/data?page=1&per_page=2")
        .await;
    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["data"].as_array().unwrap().len(), 2);
    assert_eq!(body["pagination"]["total_records"], 3);
    assert_eq!(body["pagination"]["total_pages"], 2);
    assert_eq!(body["pagination"]["next_page"], 2);

    let response = app
        .get("/api/v1/sensors/sensor-001/data?page=2&per_page=2")
        .await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn list_sensor_data_filters_by_time_range() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-001").await;
    let old = chrono::NaiveDate::from_ymd_opt(2026, 6, 1)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    let recent = chrono::NaiveDate::from_ymd_opt(2026, 7, 10)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    insert_reading_at(
        &app,
        "sensor-001",
        serde_json::json!({ "battery": 3.2 }),
        old,
    )
    .await;
    insert_reading_at(
        &app,
        "sensor-001",
        serde_json::json!({ "battery": 3.6 }),
        recent,
    )
    .await;

    let response = app
        .get("/api/v1/sensors/sensor-001/data?from=2026-07-01T00:00:00Z")
        .await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"][0]["data"]["battery"], 3.6);
    assert_eq!(body["pagination"]["total_records"], 1);

    let response = app
        .get("/api/v1/sensors/sensor-001/data?to=2026-07-01T00:00:00Z")
        .await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"][0]["data"]["battery"], 3.2);
}

#[tokio::test]
async fn list_sensors_respects_pagination() {
    let app = spawn_app().await;

    for i in 1..=5 {
        insert_sensor(&app, &format!("sensor-pg-{:03}", i)).await;
    }

    let response = app.get("/api/v1/sensors?page=1&per_page=2").await;
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["data"].as_array().unwrap().len(), 2);
    assert_eq!(body["pagination"]["total_records"], 5);
    assert_eq!(body["pagination"]["current_page"], 1);
    assert_eq!(body["pagination"]["total_pages"], 3);
}

#[tokio::test]
async fn delete_sensor_unlinks_from_its_target() {
    let app = spawn_active().await;

    insert_sensor(&app, "sensor-unlink").await;
    link_sensor_to_new_thing(&app, "sensor-unlink", "Behälter").await;

    let response = app.delete("/api/v1/sensors/sensor-unlink").await;
    assert_eq!(response.status().as_u16(), 204);

    let attachments: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sensor_attachments WHERE sensor_id = $1")
            .bind("sensor-unlink")
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(attachments, 0);
}

#[tokio::test]
async fn list_sensors_includes_latest_reading() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-latest").await;
    insert_reading(
        &app,
        "sensor-latest",
        serde_json::json!({"temperature": 22.5}),
    )
    .await;

    let response = app.get("/api/v1/sensors").await;
    let body: serde_json::Value = response.json().await.unwrap();

    let sensor = &body["data"][0];
    assert_eq!(sensor["id"], "sensor-latest");

    let latest = &sensor["latest_data"];
    assert!(
        !latest.is_null(),
        "latest_data should be present in the list response, got: {sensor}"
    );
    assert_eq!(latest["data"]["temperature"], 22.5);
    assert!(latest["id"].is_string());
    assert!(latest["created_at"].is_string());
    assert!(latest["updated_at"].is_string());
}

#[tokio::test]
async fn sensor_list_searches_eui_and_model_name() {
    let app = spawn_app().await;
    let level = level_model_id(&app).await;
    let probe = probe_model_id(&app).await;
    insert_sensor_with_model(&app, "eui-a81758fffe0c3b52", level, true).await;
    insert_sensor_with_model(&app, "eui-b91869fffe1d4c63", probe, true).await;

    // Matches neither EUI, only the `Test-Probe` model name.
    assert_eq!(
        list_ids(&app, "q=probe").await,
        vec!["eui-b91869fffe1d4c63".to_owned()]
    );
    assert_eq!(
        list_ids(&app, "q=A81758").await,
        vec!["eui-a81758fffe0c3b52".to_owned()]
    );
}

#[tokio::test]
async fn sensor_list_filters_by_attachment() {
    let app = spawn_active().await;
    insert_sensor(&app, "eui-000000000000000a").await;
    insert_sensor(&app, "eui-000000000000000b").await;
    link_sensor_to_new_thing(&app, "eui-000000000000000a", "a").await;

    assert_eq!(
        list_ids(&app, "attached=true").await,
        vec!["eui-000000000000000a".to_owned()]
    );
    assert_eq!(
        list_ids(&app, "attached=false").await,
        vec!["eui-000000000000000b".to_owned()]
    );
    assert_eq!(
        list_ids(&app, "module=test_module").await,
        vec!["eui-000000000000000a".to_owned()]
    );
}

#[tokio::test]
async fn sensor_list_filters_by_repeated_ids() {
    let app = spawn_app().await;
    insert_sensor(&app, "eui-000000000000000a").await;
    insert_sensor(&app, "eui-000000000000000b").await;
    insert_sensor(&app, "eui-000000000000000c").await;

    assert_eq!(
        list_ids(&app, "id=eui-000000000000000a&id=eui-000000000000000b").await,
        vec![
            "eui-000000000000000a".to_owned(),
            "eui-000000000000000b".to_owned()
        ]
    );
}

#[tokio::test]
async fn sensor_list_labels_and_locates_the_target() {
    let app = spawn_active().await;
    insert_sensor(&app, "eui-000000000000000a").await;
    insert_sensor(&app, "eui-000000000000000b").await;
    link_sensor_to_new_thing(&app, "eui-000000000000000a", "Nord").await;

    let body: serde_json::Value = app.get("/api/v1/sensors").await.json().await.unwrap();
    let sensors = body["data"].as_array().unwrap();

    let attached = &sensors[0];
    assert_eq!(attached["id"], "eui-000000000000000a");
    assert_eq!(attached["target"]["module"], "test_module");
    assert_eq!(attached["target"]["kind"], "thing");
    assert_eq!(attached["target_label"], "Nord");
    assert_eq!(attached["location"]["latitude"], 54.79);

    // Without a target there is nothing to label or locate.
    let unattached = &sensors[1];
    assert_eq!(unattached["id"], "eui-000000000000000b");
    assert!(unattached["target_label"].is_null());
    assert!(unattached["location"].is_null());
}

#[tokio::test]
async fn sensor_list_model_parameter_is_repeatable() {
    let app = spawn_app().await;
    let level = level_model_id(&app).await;
    let probe = probe_model_id(&app).await;
    insert_sensor_with_model(&app, "eui-000000000000000a", level, true).await;
    insert_sensor_with_model(&app, "eui-000000000000000b", probe, true).await;

    assert_eq!(
        list_ids(&app, &format!("model_id={level}")).await,
        vec!["eui-000000000000000a".to_owned()]
    );
    assert_eq!(
        list_ids(&app, &format!("model_id={level}&model_id={probe}"))
            .await
            .len(),
        2
    );
}

#[tokio::test]
async fn sensor_list_sorts_by_last_reading_descending() {
    let app = spawn_app().await;
    insert_sensor(&app, "eui-000000000000000a").await;
    insert_sensor(&app, "eui-000000000000000b").await;
    insert_reading(&app, "eui-000000000000000a", serde_json::json!({"n": 1})).await;
    insert_reading(&app, "eui-000000000000000b", serde_json::json!({"n": 2})).await;

    let ids = list_ids(&app, "sort=last_reading&order=desc").await;

    assert_eq!(
        ids.first().map(String::as_str),
        Some("eui-000000000000000b")
    );
}

#[tokio::test]
async fn sensor_list_reports_the_prefilter_total() {
    let app = spawn_app().await;
    insert_sensor(&app, "eui-000000000000000a").await;
    insert_sensor(&app, "eui-000000000000000b").await;

    let body: serde_json::Value = app
        .get("/api/v1/sensors?q=000000000000000a")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(body["pagination"]["total_records"], 1);
    assert_eq!(body["pagination"]["total_unfiltered"], 2);
}

#[tokio::test]
async fn sensor_list_rejects_an_overlong_search_term() {
    let app = spawn_app().await;

    let response = app
        .get(&format!("/api/v1/sensors?q={}", "x".repeat(101)))
        .await;

    assert_eq!(response.status().as_u16(), 400);
    let body: serde_json::Value = response.json().await.unwrap();
    assert!(body["error"].is_string());
}
