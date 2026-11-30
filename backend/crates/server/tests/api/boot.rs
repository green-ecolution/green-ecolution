use serde_json::{Value, json};

use crate::helpers::spawn_bare;

#[tokio::test]
async fn the_core_boots_without_any_module() {
    let app = spawn_bare().await;

    let modules = app.get("/api/v1/modules").await;
    assert_eq!(modules.status().as_u16(), 200);
    let body: Value = modules.json().await.unwrap();
    assert_eq!(body["modules"], json!([]));

    let health = app.get("/api/health").await;
    assert_eq!(health.status().as_u16(), 200);

    let statistics = app.get("/api/v1/info/statistics").await;
    assert_eq!(statistics.status().as_u16(), 200);
    let body: Value = statistics.json().await.unwrap();
    assert_eq!(body["modules"], json!([]));
}

#[tokio::test]
async fn plans_without_a_planning_module_are_rejected() {
    let app = spawn_bare().await;

    let resp = app.get("/api/v1/plans?module=test_module").await;

    let status = resp.status().as_u16();
    assert!((400..500).contains(&status), "got {status}");
    let body: Value = resp.json().await.unwrap();
    assert!(body["code"].is_string(), "{body}");
}
