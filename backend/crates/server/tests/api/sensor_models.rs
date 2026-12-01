use crate::helpers::{probe_model_id, spawn_app};
use testkit::test_module::{LEVEL_MODEL, PROBE_MODEL};

#[tokio::test]
async fn list_sensor_models_returns_seeded_models() {
    let app = spawn_app().await;
    let r = app.get("/api/v1/sensors/models").await;
    assert_eq!(r.status().as_u16(), 200);
    let body: serde_json::Value = r.json().await.unwrap();
    let arr = body.as_array().expect("models response is an array");
    let names: Vec<&str> = arr.iter().map(|m| m["name"].as_str().unwrap()).collect();
    assert!(names.contains(&LEVEL_MODEL), "names = {names:?}");
    assert!(names.contains(&PROBE_MODEL), "names = {names:?}");
}

#[tokio::test]
async fn get_sensor_model_returns_its_abilities_per_depth() {
    let app = spawn_app().await;
    let model_id = probe_model_id(&app).await;
    let r = app
        .get(&format!("/api/v1/sensors/models/{}", model_id))
        .await;
    assert_eq!(r.status().as_u16(), 200);
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["name"], PROBE_MODEL);
    let abilities = body["abilities"].as_array().unwrap();
    assert_eq!(abilities.len(), 2, "abilities = {abilities:#?}");
    let mut depths: Vec<i64> = abilities
        .iter()
        .filter(|a| a["ability"] == "test_level")
        .filter_map(|a| a["depth_cm"].as_i64())
        .collect();
    depths.sort_unstable();
    assert_eq!(depths, vec![40, 80], "abilities = {abilities:#?}");
}

#[tokio::test]
async fn get_unknown_sensor_model_returns_404() {
    let app = spawn_app().await;
    let r = app
        .get(&format!("/api/v1/sensors/models/{}", uuid::Uuid::now_v7()))
        .await;
    assert_eq!(r.status().as_u16(), 404);
}
