use crate::helpers::{registered_resources, spawn_app};

#[tokio::test]
async fn permissions_endpoint_lists_the_catalog_of_every_registered_module() {
    let app = spawn_app().await;
    let perms: serde_json::Value = app.get("/api/v1/permissions").await.json().await.unwrap();
    let expected: Vec<String> = domain::authorization::ResourceCatalog::new(registered_resources())
        .unwrap()
        .permissions()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(perms, serde_json::json!(expected));
    assert!(
        perms
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("tree:read"))
    );
}
