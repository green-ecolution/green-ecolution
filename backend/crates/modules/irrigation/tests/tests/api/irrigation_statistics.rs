use crate::helpers::spawn_app;

fn cluster_count(body: &serde_json::Value) -> Option<i64> {
    body["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["module"] == "irrigation" && m["kind"] == "cluster")
        .map(|m| m["count"].as_i64().unwrap())
}

#[tokio::test]
async fn statistics_count_no_clusters_in_an_empty_database() {
    let app = spawn_app().await;

    let body: serde_json::Value = app
        .get("/api/v1/info/statistics")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(cluster_count(&body), Some(0));
}

#[tokio::test]
async fn statistics_report_the_cluster_count() {
    let app = spawn_app().await;
    let cluster = serde_json::json!({
        "name": "Cluster 1",
        "address": "Test",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": []
    });
    app.post_json("/api/v1/irrigation/clusters", &cluster).await;

    let body: serde_json::Value = app
        .get("/api/v1/info/statistics")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(cluster_count(&body), Some(1));
}
