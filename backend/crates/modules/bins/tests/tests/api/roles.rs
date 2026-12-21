use crate::helpers::spawn_app;

const ROOT_ORG_ID: &str = "01980000-0000-7000-8000-000000000001";

#[tokio::test]
async fn a_new_organization_gets_a_waste_collection_copy() {
    let app = spawn_app().await;
    let org: serde_json::Value = app
        .post_json(
            "/api/v1/organizations",
            &serde_json::json!({ "name": "Neue Orga", "parent_id": ROOT_ORG_ID }),
        )
        .await
        .json()
        .await
        .unwrap();
    let org_id = org["id"].as_str().unwrap();

    let roles: serde_json::Value = app
        .get(&format!("/api/v1/organizations/{org_id}/roles"))
        .await
        .json()
        .await
        .unwrap();
    let copy = roles
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "Abfallsammlung")
        .expect("organization has no Abfallsammlung copy");
    let permissions = copy["permissions"].as_array().unwrap();
    assert!(permissions.iter().any(|p| p == "waste_bin:create"));
    assert!(permissions.iter().any(|p| p == "collection_plan:read"));
}
