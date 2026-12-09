use crate::helpers::spawn_app;

fn tree_count(body: &serde_json::Value) -> Option<i64> {
    body["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["module"] == "trees" && m["kind"] == "tree")
        .map(|m| m["count"].as_i64().unwrap())
}

#[tokio::test]
async fn statistics_count_no_trees_in_an_empty_database() {
    let app = spawn_app().await;

    let body: serde_json::Value = app
        .get("/api/v1/info/statistics")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(tree_count(&body), Some(0));
}

#[tokio::test]
async fn statistics_report_the_tree_count() {
    let app = spawn_app().await;
    for i in 1..=2 {
        let tree = serde_json::json!({
            "species": "Eiche",
            "number": format!("T-STAT-{i}"),
            "planting_year": 2020,
            "latitude": 53.55,
            "longitude": 9.99,
            "description": "Test"
        });
        app.post_json("/api/v1/trees", &tree).await;
    }

    let body: serde_json::Value = app
        .get("/api/v1/info/statistics")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(tree_count(&body), Some(2));
}
