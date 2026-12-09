//! The tree routes are the module's own handlers, so they must use the core's
//! JSON-rejecting extractors as well.

use crate::helpers::spawn_app;

fn content_type(response: &reqwest::Response) -> Option<&str> {
    response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
}

#[tokio::test]
async fn a_malformed_tree_id_is_rejected_as_json() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/trees/not-a-uuid").await;

    assert_eq!(response.status(), 400);
    assert!(
        content_type(&response).is_some_and(|value| value.starts_with("application/json")),
        "got {:?}",
        content_type(&response)
    );

    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["code"], "request.malformed_path_parameter");
}

#[tokio::test]
async fn a_malformed_tree_list_query_is_rejected_as_json() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/trees?page=not-a-number").await;

    assert_eq!(response.status(), 400);
    assert!(
        content_type(&response).is_some_and(|value| value.starts_with("application/json")),
        "got {:?}",
        content_type(&response)
    );

    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["code"], "request.malformed_query_parameter");
}
