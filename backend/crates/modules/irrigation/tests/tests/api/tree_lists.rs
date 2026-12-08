use serde_json::json;
use testkit::{TestApp, install_plugin};

use crate::helpers::{IrrigationFixtures, spawn_app, spawn_app_with_plugins};

async fn create_tree_with(
    app: &TestApp,
    number: &str,
    planting_year: i32,
    cluster_id: Option<&str>,
) -> String {
    let mut body = serde_json::json!({
        "species": "Eiche",
        "number": number,
        "planting_year": planting_year,
        "latitude": 54.79,
        "longitude": 9.43,
        "description": "Testbaum"
    });
    if let Some(cid) = cluster_id {
        body["tree_cluster_id"] = serde_json::json!(cid);
    }
    let resp = app.post_json("/api/v1/trees", &body).await;
    assert_eq!(resp.status().as_u16(), 201);
    let tree: serde_json::Value = resp.json().await.unwrap();
    tree["id"].as_str().unwrap().to_string()
}

fn numbers(body: &serde_json::Value) -> Vec<String> {
    body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["number"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_tree_markers_filters_by_watering_status() {
    let app = spawn_app().await;

    let body = serde_json::json!({
        "species": "Eiche",
        "number": "T-WS",
        "planting_year": 2020,
        "latitude": 54.79,
        "longitude": 9.44,
        "description": "x"
    });
    let resp = app.post_json("/api/v1/trees", &body).await;
    assert_eq!(resp.status().as_u16(), 201);

    // The seeded tree's status is `unknown` (no sensor). Filtering by `unknown`
    // should return it; filtering by `good` should not.
    let resp = app
        .get("/api/v1/trees/markers?bbox=54.78,9.40,54.81,9.46&watering_status=unknown")
        .await;
    assert_eq!(resp.status().as_u16(), 200);
    let json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(json["data"].as_array().unwrap().len(), 1);

    let resp = app
        .get("/api/v1/trees/markers?bbox=54.78,9.40,54.81,9.46&watering_status=good")
        .await;
    assert_eq!(resp.status().as_u16(), 200);
    let json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(json["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn list_tree_markers_accepts_repeated_watering_statuses() {
    let app = spawn_app().await;
    create_tree_with(&app, "T-001", 2018, None).await;

    let response = app
        .get("/api/v1/trees/markers?bbox=54.78,9.40,54.81,9.46&watering_status=good&watering_status=unknown")
        .await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    // freshly created trees have status "unknown"
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_filters_by_has_cluster() {
    let app = spawn_app().await;
    let cluster_body = serde_json::json!({
        "name": "Stadtpark",
        "address": "Parkweg 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": []
    });
    let cluster_resp = app.post_json("/api/v1/clusters", &cluster_body).await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    let cluster_id = cluster["id"].as_str().unwrap();

    create_tree_with(&app, "T-001", 2018, Some(cluster_id)).await;
    create_tree_with(&app, "T-002", 2020, None).await;

    let response = app.get("/api/v1/trees?has_cluster=true").await;
    let body: serde_json::Value = response.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["number"], "T-001");

    let response = app.get("/api/v1/trees?has_cluster=false").await;
    let body: serde_json::Value = response.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["number"], "T-002");
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_filters_by_watering_status() {
    let app = spawn_app().await;
    create_tree_with(&app, "T-001", 2018, None).await;
    create_tree_with(&app, "T-002", 2020, None).await;

    // freshly created trees have status "unknown"
    let response = app.get("/api/v1/trees?watering_status=unknown").await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 2);

    let response = app.get("/api/v1/trees?watering_status=good").await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn list_trees_combines_filters() {
    let app = spawn_app().await;
    create_tree_with(&app, "T-001", 2018, None).await;
    create_tree_with(&app, "T-002", 2020, None).await;

    let response = app
        .get("/api/v1/trees?planting_year=2018&watering_status=unknown")
        .await;

    let body: serde_json::Value = response.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["number"], "T-001");
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_rejects_invalid_watering_status() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/trees?watering_status=bogus").await;

    assert_eq!(response.status().as_u16(), 400);
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_still_accepts_the_previous_just_watered_spelling() {
    let app = spawn_app().await;
    create_tree_with(&app, "T-001", 2018, None).await;

    // The label was renamed to `just_watered`; the space-carrying spelling stays
    // accepted as a serde alias so existing callers keep working.
    let response = app
        .get("/api/v1/trees?watering_status=just%20watered")
        .await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_accepts_the_canonical_just_watered_status() {
    let app = spawn_app().await;
    create_tree_with(&app, "T-001", 2018, None).await;

    let response = app.get("/api/v1/trees?watering_status=just_watered").await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_includes_cluster_name() {
    let app = spawn_app().await;

    let cluster = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Solitüde Strand",
                "address": "Strandweg 1",
                "description": "Testgruppe",
                "soil_condition": "Su3",
                "tree_ids": []
            }),
        )
        .await
        .json::<serde_json::Value>()
        .await
        .unwrap();
    let cluster_id = cluster["id"].as_str().unwrap().to_string();

    app.post_json(
        "/api/v1/trees",
        &serde_json::json!({
            "species": "Eiche",
            "number": "T-100",
            "planting_year": 2020,
            "latitude": 53.55,
            "longitude": 9.99,
            "description": "",
            "tree_cluster_id": cluster_id
        }),
    )
    .await;

    app.post_json(
        "/api/v1/trees",
        &serde_json::json!({
            "species": "Buche",
            "number": "T-200",
            "planting_year": 2021,
            "latitude": 53.56,
            "longitude": 9.98,
            "description": ""
        }),
    )
    .await;

    let body: serde_json::Value = app.get("/api/v1/trees").await.json().await.unwrap();
    let rows = body["data"].as_array().unwrap();

    let with_cluster = rows
        .iter()
        .find(|t| t["number"] == "T-100")
        .expect("tree with cluster is listed");
    assert_eq!(with_cluster["tree_cluster_name"], "Solitüde Strand");

    let without_cluster = rows
        .iter()
        .find(|t| t["number"] == "T-200")
        .expect("tree without cluster is listed");
    assert!(without_cluster.get("tree_cluster_name").is_none());
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_filters_by_cluster_id() {
    let app = spawn_app().await;

    let cluster = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Campusallee",
                "address": "Campusweg 1",
                "description": "Testgruppe",
                "soil_condition": "Su3",
                "tree_ids": []
            }),
        )
        .await
        .json::<serde_json::Value>()
        .await
        .unwrap();
    let cluster_id = cluster["id"].as_str().unwrap().to_string();

    let other_cluster = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Nordstrand",
                "address": "Nordstrandweg 1",
                "description": "Zweite Testgruppe",
                "soil_condition": "Su3",
                "tree_ids": []
            }),
        )
        .await
        .json::<serde_json::Value>()
        .await
        .unwrap();
    let other_cluster_id = other_cluster["id"].as_str().unwrap().to_string();

    app.post_json(
        "/api/v1/trees",
        &serde_json::json!({
            "species": "Eiche",
            "number": "T-400",
            "planting_year": 2020,
            "latitude": 53.55,
            "longitude": 9.99,
            "description": "",
            "tree_cluster_id": cluster_id
        }),
    )
    .await;

    app.post_json(
        "/api/v1/trees",
        &serde_json::json!({
            "species": "Ulme",
            "number": "T-450",
            "planting_year": 2022,
            "latitude": 53.57,
            "longitude": 9.97,
            "description": "",
            "tree_cluster_id": other_cluster_id
        }),
    )
    .await;

    app.post_json(
        "/api/v1/trees",
        &serde_json::json!({
            "species": "Buche",
            "number": "T-500",
            "planting_year": 2021,
            "latitude": 53.56,
            "longitude": 9.98,
            "description": ""
        }),
    )
    .await;

    let body: serde_json::Value = app
        .get(&format!("/api/v1/trees?cluster_id={cluster_id}"))
        .await
        .json()
        .await
        .unwrap();

    let rows = body["data"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["number"], "T-400");
    assert_eq!(body["pagination"]["total_records"], 1);

    // The frontend sends several cluster_id values at once (one dropdown can
    // select multiple groups), so the filter has to be repeatable, not just
    // single-valued.
    let body: serde_json::Value = app
        .get(&format!(
            "/api/v1/trees?cluster_id={cluster_id}&cluster_id={other_cluster_id}"
        ))
        .await
        .json()
        .await
        .unwrap();

    let rows = body["data"].as_array().unwrap();
    let numbers: Vec<&str> = rows.iter().map(|t| t["number"].as_str().unwrap()).collect();
    assert_eq!(numbers.len(), 2);
    assert!(numbers.contains(&"T-400"));
    assert!(numbers.contains(&"T-450"));
    assert_eq!(body["pagination"]["total_records"], 2);
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_sorts_by_status_with_critical_first() {
    let app = spawn_app().await;

    for (number, status) in [("T-010", "good"), ("T-011", "bad"), ("T-012", "moderate")] {
        let created: serde_json::Value = app
            .post_json(
                "/api/v1/trees",
                &serde_json::json!({
                    "species": "Eiche",
                    "number": number,
                    "planting_year": 2020,
                    "latitude": 53.55,
                    "longitude": 9.99,
                    "description": ""
                }),
            )
            .await
            .json()
            .await
            .unwrap();
        app.set_watering_status(created["id"].as_str().unwrap(), status)
            .await;
    }

    let body: serde_json::Value = app
        .get("/api/v1/trees?sort=status&order=asc")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(numbers(&body), vec!["T-011", "T-012", "T-010"]);
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_sorts_by_cluster_name_with_unassigned_last() {
    let app = spawn_app().await;

    let bahnhofsviertel = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Bahnhofsviertel",
                "address": "Bahnhofstraße 1",
                "description": "Testgruppe",
                "soil_condition": "Su3",
                "tree_ids": []
            }),
        )
        .await
        .json::<serde_json::Value>()
        .await
        .unwrap();
    let bahnhofsviertel_id = bahnhofsviertel["id"].as_str().unwrap().to_string();

    let alsterufer = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Alsterufer",
                "address": "Alsterweg 1",
                "description": "Testgruppe",
                "soil_condition": "Su3",
                "tree_ids": []
            }),
        )
        .await
        .json::<serde_json::Value>()
        .await
        .unwrap();
    let alsterufer_id = alsterufer["id"].as_str().unwrap().to_string();

    app.post_json(
        "/api/v1/trees",
        &serde_json::json!({
            "species": "Eiche",
            "number": "T-020",
            "planting_year": 2020,
            "latitude": 53.55,
            "longitude": 9.99,
            "description": ""
        }),
    )
    .await;
    app.post_json(
        "/api/v1/trees",
        &serde_json::json!({
            "species": "Buche",
            "number": "T-021",
            "planting_year": 2020,
            "latitude": 53.56,
            "longitude": 9.98,
            "description": "",
            "tree_cluster_id": bahnhofsviertel_id
        }),
    )
    .await;
    app.post_json(
        "/api/v1/trees",
        &serde_json::json!({
            "species": "Linde",
            "number": "T-022",
            "planting_year": 2020,
            "latitude": 53.57,
            "longitude": 9.97,
            "description": "",
            "tree_cluster_id": alsterufer_id
        }),
    )
    .await;

    let asc: serde_json::Value = app
        .get("/api/v1/trees?sort=cluster&order=asc")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(numbers(&asc), vec!["T-022", "T-021", "T-020"]);

    let desc: serde_json::Value = app
        .get("/api/v1/trees?sort=cluster&order=desc")
        .await
        .json()
        .await
        .unwrap();
    // NULLS LAST holds in both directions, so the tree without a cluster stays
    // at the end rather than jumping to the front.
    assert_eq!(numbers(&desc), vec!["T-021", "T-022", "T-020"]);
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_sorts_by_last_watered_in_both_directions() {
    let app = spawn_app().await;

    for (number, watered) in [
        ("T-030", Some("2026-02-15T08:00:00Z")),
        ("T-031", Some("2026-01-10T08:00:00Z")),
        ("T-032", Some("2026-03-20T08:00:00Z")),
        ("T-033", None),
    ] {
        let created: serde_json::Value = app
            .post_json(
                "/api/v1/trees",
                &serde_json::json!({
                    "species": "Eiche",
                    "number": number,
                    "planting_year": 2020,
                    "latitude": 53.55,
                    "longitude": 9.99,
                    "description": ""
                }),
            )
            .await
            .json()
            .await
            .unwrap();
        if let Some(watered_at) = watered {
            app.set_last_watered(created["id"].as_str().unwrap(), watered_at)
                .await;
        }
    }

    let asc: serde_json::Value = app
        .get("/api/v1/trees?sort=last_watered&order=asc")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(numbers(&asc), vec!["T-031", "T-030", "T-032", "T-033"]);

    let desc: serde_json::Value = app
        .get("/api/v1/trees?sort=last_watered&order=desc")
        .await
        .json()
        .await
        .unwrap();
    // T-033 (never watered) stays last in both directions: NULLS LAST.
    assert_eq!(numbers(&desc), vec!["T-032", "T-030", "T-031", "T-033"]);
}

#[tokio::test]
#[ignore = "GECO-45 Task 7: contributed filter/sort"]
async fn list_trees_sorts_by_status_descending() {
    let app = spawn_app().await;

    for (number, status) in [("T-040", "good"), ("T-041", "bad"), ("T-042", "moderate")] {
        let created: serde_json::Value = app
            .post_json(
                "/api/v1/trees",
                &serde_json::json!({
                    "species": "Eiche",
                    "number": number,
                    "planting_year": 2020,
                    "latitude": 53.55,
                    "longitude": 9.99,
                    "description": ""
                }),
            )
            .await
            .json()
            .await
            .unwrap();
        app.set_watering_status(created["id"].as_str().unwrap(), status)
            .await;
    }

    let body: serde_json::Value = app
        .get("/api/v1/trees?sort=status&order=desc")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(numbers(&body), vec!["T-040", "T-042", "T-041"]);
}

fn item(external_id: &str, species: &str) -> serde_json::Value {
    json!({
        "external_id": external_id,
        "number": "FL-001",
        "species": species,
        "planting_year": 1998,
        "latitude": 54.7836,
        "longitude": 9.4321,
        "description": null,
        "additional_info": { "objectid": 12345 }
    })
}

#[tokio::test]
async fn creating_and_importing_write_no_state_row() {
    let app = spawn_app_with_plugins().await;
    let key = install_plugin(&app, "kataster", &["tree:create", "tree:update"]).await;
    let imported = app
        .post_json_with_bearer(
            "/api/v1/trees/plugins/ingest",
            &json!({ "items": [item("1", "Quercus robur")] }),
            &key,
        )
        .await;
    assert_eq!(imported.status().as_u16(), 200);
    let created = app
        .post_json(
            "/api/v1/trees",
            &json!({
                "species": "Eiche", "number": "T-NO-STATE", "planting_year": 2020,
                "latitude": 54.79, "longitude": 9.44, "description": ""
            }),
        )
        .await;
    assert_eq!(created.status().as_u16(), 201);

    let trees: i64 = sqlx::query_scalar("SELECT count(*) FROM trees")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    let states: i64 = sqlx::query_scalar("SELECT count(*) FROM irrigation_tree_states")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!((trees, states), (2, 0));
}
