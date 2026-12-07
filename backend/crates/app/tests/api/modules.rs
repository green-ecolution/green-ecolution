use serde_json::json;
use uuid::Uuid;

use crate::helpers::{default_on_module_keys, listed_keys, module_keys, spawn_app};
use testkit::ROOT_ORG_ID;

#[tokio::test]
async fn list_holds_the_registered_modules() {
    let app = spawn_app().await;
    let resp = app.get("/api/v1/modules").await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(listed_keys(&body["modules"]), module_keys(&[]));
    assert!(
        body["organizations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["organization_id"] == ROOT_ORG_ID.to_string()
                && o["active"] == json!(default_on_module_keys()))
    );
}

#[tokio::test]
async fn switching_an_unknown_module_is_rejected() {
    let app = spawn_app().await;
    let resp = app
        .put_json(
            &format!("/api/v1/organizations/{ROOT_ORG_ID}/modules"),
            &json!({ "modules": { "nope": true } }),
        )
        .await;
    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "module.unknown");
}

#[tokio::test]
async fn unknown_organization_is_not_found() {
    let app = spawn_app().await;
    let resp = app
        .get(&format!("/api/v1/organizations/{}/modules", Uuid::now_v7()))
        .await;
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn the_root_switches_a_module_and_reports_it() {
    let app = spawn_app().await;
    let path = format!("/api/v1/organizations/{ROOT_ORG_ID}/modules");
    let resp = app
        .put_json(&path, &json!({ "modules": { "waste": true } }))
        .await;
    assert_eq!(resp.status(), 200);

    let body: serde_json::Value = app.get(&path).await.json().await.unwrap();
    let waste = body["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["key"] == "waste")
        .unwrap();
    assert_eq!(waste["enabled"], true);
    assert_eq!(waste["switchable"], true);
    for gone in [
        "own_value",
        "inherited_enabled",
        "set_by",
        "origin",
        "source",
    ] {
        assert!(
            waste.get(gone).is_none(),
            "{gone} is gone from the response"
        );
    }
}
