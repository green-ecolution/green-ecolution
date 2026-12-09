use serde_json::json;
use testkit::{TestApp, install_plugin};

use crate::helpers::{IrrigationFixtures, join_cluster, spawn_app, spawn_app_with_plugins};

async fn create_tree_with(app: &TestApp, number: &str, planting_year: i32) -> String {
    let body = serde_json::json!({
        "species": "Eiche",
        "number": number,
        "planting_year": planting_year,
        "latitude": 54.79,
        "longitude": 9.43,
        "description": "Testbaum"
    });
    let resp = app.post_json("/api/v1/trees", &body).await;
    assert_eq!(resp.status().as_u16(), 201);
    let tree: serde_json::Value = resp.json().await.unwrap();
    tree["id"].as_str().unwrap().to_string()
}

async fn create_cluster(app: &TestApp, name: &str) -> String {
    let cluster: serde_json::Value = app
        .post_json(
            "/api/v1/irrigation/clusters",
            &serde_json::json!({
                "name": name,
                "address": "Parkweg 1",
                "description": "Testgruppe",
                "soil_condition": "Su3",
                "tree_ids": []
            }),
        )
        .await
        .json()
        .await
        .unwrap();
    cluster["id"].as_str().unwrap().to_string()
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
        .get("/api/v1/trees/markers?bbox=54.78,9.40,54.81,9.46&irrigation.watering_status=unknown")
        .await;
    assert_eq!(resp.status().as_u16(), 200);
    let json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(json["data"].as_array().unwrap().len(), 1);

    let resp = app
        .get("/api/v1/trees/markers?bbox=54.78,9.40,54.81,9.46&irrigation.watering_status=good")
        .await;
    assert_eq!(resp.status().as_u16(), 200);
    let json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(json["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn list_tree_markers_accepts_repeated_watering_statuses() {
    let app = spawn_app().await;
    create_tree_with(&app, "T-001", 2018).await;

    let response = app
        .get("/api/v1/trees/markers?bbox=54.78,9.40,54.81,9.46&irrigation.watering_status=good&irrigation.watering_status=unknown")
        .await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    // freshly created trees have status "unknown"
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn list_trees_filters_by_has_cluster() {
    let app = spawn_app().await;
    let cluster_id = create_cluster(&app, "Stadtpark").await;

    let clustered = create_tree_with(&app, "T-001", 2018).await;
    join_cluster(&app, &cluster_id, &clustered).await;
    create_tree_with(&app, "T-002", 2020).await;

    let response = app.get("/api/v1/trees?irrigation.cluster=any").await;
    let body: serde_json::Value = response.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["number"], "T-001");

    let response = app.get("/api/v1/trees?irrigation.cluster=none").await;
    let body: serde_json::Value = response.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["number"], "T-002");
}

#[tokio::test]
async fn list_trees_filters_by_watering_status() {
    let app = spawn_app().await;
    create_tree_with(&app, "T-001", 2018).await;
    create_tree_with(&app, "T-002", 2020).await;

    // freshly created trees have status "unknown"
    let response = app
        .get("/api/v1/trees?irrigation.watering_status=unknown")
        .await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 2);

    let response = app
        .get("/api/v1/trees?irrigation.watering_status=good")
        .await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn list_trees_combines_filters() {
    let app = spawn_app().await;
    create_tree_with(&app, "T-001", 2018).await;
    create_tree_with(&app, "T-002", 2020).await;

    let response = app
        .get("/api/v1/trees?planting_year=2018&irrigation.watering_status=unknown")
        .await;

    let body: serde_json::Value = response.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["number"], "T-001");
}

#[tokio::test]
async fn list_trees_rejects_invalid_watering_status() {
    let app = spawn_app().await;

    let response = app
        .get("/api/v1/trees?irrigation.watering_status=bogus")
        .await;

    assert_eq!(response.status().as_u16(), 400);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["code"], "request.validation_failed");
}

#[tokio::test]
async fn list_trees_still_accepts_the_previous_just_watered_spelling() {
    let app = spawn_app().await;
    let watered = create_tree_with(&app, "T-001", 2018).await;
    create_tree_with(&app, "T-002", 2018).await;
    app.set_watering_status(&watered, "just_watered").await;

    // The label was renamed to `just_watered`; the space-carrying spelling stays
    // accepted as a serde alias so existing callers keep working.
    let response = app
        .get("/api/v1/trees?irrigation.watering_status=just%20watered")
        .await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(numbers(&body), vec!["T-001"]);
}

#[tokio::test]
async fn list_trees_accepts_the_canonical_just_watered_status() {
    let app = spawn_app().await;
    let watered = create_tree_with(&app, "T-001", 2018).await;
    create_tree_with(&app, "T-002", 2018).await;
    app.set_watering_status(&watered, "just_watered").await;

    let response = app
        .get("/api/v1/trees?irrigation.watering_status=just_watered")
        .await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(numbers(&body), vec!["T-001"]);
}

#[tokio::test]
async fn listed_trees_get_their_cluster_name_from_the_states() {
    let app = spawn_app().await;
    let cluster_id = create_cluster(&app, "Solitüde Strand").await;
    let clustered = create_tree_with(&app, "T-100", 2020).await;
    join_cluster(&app, &cluster_id, &clustered).await;
    create_tree_with(&app, "T-200", 2021).await;

    // The tree list belongs to trees; irrigation answers the cluster of the
    // listed trees through its states.
    let body: serde_json::Value = app.get("/api/v1/trees").await.json().await.unwrap();
    let rows = body["data"].as_array().unwrap();
    let id_of = |number: &str| {
        rows.iter()
            .find(|t| t["number"] == number)
            .expect("tree is listed")["id"]
            .clone()
    };
    let states: serde_json::Value = app
        .post_json(
            "/api/v1/irrigation/trees/states",
            &json!({ "ids": [id_of("T-100"), id_of("T-200")] }),
        )
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(states[&clustered]["cluster_name"], "Solitüde Strand");
    let unclustered = id_of("T-200");
    assert!(states[unclustered.as_str().unwrap()]["cluster_name"].is_null());
}

#[tokio::test]
async fn list_trees_filters_by_cluster_id() {
    let app = spawn_app().await;
    let cluster_id = create_cluster(&app, "Campusallee").await;
    let other_cluster_id = create_cluster(&app, "Nordstrand").await;

    let first = create_tree_with(&app, "T-400", 2020).await;
    join_cluster(&app, &cluster_id, &first).await;
    let second = create_tree_with(&app, "T-450", 2022).await;
    join_cluster(&app, &other_cluster_id, &second).await;
    create_tree_with(&app, "T-500", 2021).await;

    let body: serde_json::Value = app
        .get(&format!("/api/v1/trees?irrigation.cluster={cluster_id}"))
        .await
        .json()
        .await
        .unwrap();

    let rows = body["data"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["number"], "T-400");
    assert_eq!(body["pagination"]["total_records"], 1);

    // The frontend sends several cluster values at once (one dropdown can
    // select multiple groups), so the filter has to be repeatable, not just
    // single-valued.
    let body: serde_json::Value = app
        .get(&format!(
            "/api/v1/trees?irrigation.cluster={cluster_id}&irrigation.cluster={other_cluster_id}"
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
        .get("/api/v1/trees?sort=irrigation.watering_status&order=asc")
        .await
        .json()
        .await
        .unwrap();

    assert_eq!(numbers(&body), vec!["T-011", "T-012", "T-010"]);
}

#[tokio::test]
async fn list_trees_sorts_by_cluster_name_with_unassigned_last() {
    let app = spawn_app().await;

    let bahnhofsviertel_id = create_cluster(&app, "Bahnhofsviertel").await;
    let alsterufer_id = create_cluster(&app, "Alsterufer").await;

    create_tree_with(&app, "T-020", 2020).await;
    let in_bahnhofsviertel = create_tree_with(&app, "T-021", 2020).await;
    join_cluster(&app, &bahnhofsviertel_id, &in_bahnhofsviertel).await;
    let in_alsterufer = create_tree_with(&app, "T-022", 2020).await;
    join_cluster(&app, &alsterufer_id, &in_alsterufer).await;

    let asc: serde_json::Value = app
        .get("/api/v1/trees?sort=irrigation.cluster&order=asc")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(numbers(&asc), vec!["T-022", "T-021", "T-020"]);

    let desc: serde_json::Value = app
        .get("/api/v1/trees?sort=irrigation.cluster&order=desc")
        .await
        .json()
        .await
        .unwrap();
    // NULLS LAST holds in both directions, so the tree without a cluster stays
    // at the end rather than jumping to the front.
    assert_eq!(numbers(&desc), vec!["T-021", "T-022", "T-020"]);
}

#[tokio::test]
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
        .get("/api/v1/trees?sort=irrigation.last_watered&order=asc")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(numbers(&asc), vec!["T-031", "T-030", "T-032", "T-033"]);

    let desc: serde_json::Value = app
        .get("/api/v1/trees?sort=irrigation.last_watered&order=desc")
        .await
        .json()
        .await
        .unwrap();
    // T-033 (never watered) stays last in both directions: NULLS LAST.
    assert_eq!(numbers(&desc), vec!["T-032", "T-030", "T-031", "T-033"]);
}

#[tokio::test]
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
        .get("/api/v1/trees?sort=irrigation.watering_status&order=desc")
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
