use std::collections::BTreeSet;

use serde_json::{Value, json};
use testkit::{ROOT_ORG_ID, TestApp, set_module};
use uuid::Uuid;

use crate::helpers::{IrrigationFixtures, NewTree, insert_tree, spawn_app};

async fn list(app: &TestApp, query: &str) -> Value {
    let res = app.get(&format!("/api/v1/trees{query}")).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    res.json().await.unwrap()
}

fn numbers(list: &Value) -> Vec<String> {
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["number"].as_str().unwrap().to_owned())
        .collect()
}

fn sorted(mut numbers: Vec<String>) -> Vec<String> {
    numbers.sort();
    numbers
}

async fn create_cluster(app: &TestApp, name: &str, tree_ids: &[Uuid]) -> String {
    let res = app
        .post_json(
            "/api/v1/irrigation/clusters",
            &json!({
                "name": name,
                "address": "Parkweg 1",
                "description": "Testgruppe",
                "soil_condition": "Su3",
                "tree_ids": tree_ids,
            }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    let cluster: Value = res.json().await.unwrap();
    cluster["id"].as_str().unwrap().to_owned()
}

/// Every page of the list, three trees at a time.
async fn all_pages(app: &TestApp, query: &str) -> Vec<String> {
    let mut seen = Vec::new();
    for page in 1.. {
        let body = list(app, &format!("{query}&per_page=3&page={page}")).await;
        let numbers = numbers(&body);
        if numbers.is_empty() {
            break;
        }
        seen.extend(numbers);
    }
    seen
}

#[tokio::test]
async fn watering_status_unknown_matches_trees_without_row() {
    let app = spawn_app().await;
    insert_tree(&app, NewTree::numbered("T-NO-ROW")).await;
    let watered = insert_tree(&app, NewTree::numbered("T-ROW-UNKNOWN")).await;
    let dry = insert_tree(&app, NewTree::numbered("T-BAD")).await;
    app.set_last_watered(&watered.to_string(), "2026-03-20T08:00:00Z")
        .await;
    app.set_watering_status(&dry.to_string(), "bad").await;

    assert_eq!(
        sorted(numbers(
            &list(&app, "?irrigation.watering_status=unknown").await
        )),
        ["T-NO-ROW", "T-ROW-UNKNOWN"]
    );
    assert_eq!(
        numbers(&list(&app, "?irrigation.watering_status=bad").await),
        ["T-BAD"]
    );
}

#[tokio::test]
async fn cluster_none_and_any() {
    let app = spawn_app().await;
    insert_tree(&app, NewTree::numbered("T-NO-ROW")).await;
    let left = insert_tree(&app, NewTree::numbered("T-NULL-CLUSTER")).await;
    let member = insert_tree(&app, NewTree::numbered("T-MEMBER")).await;
    app.set_watering_status(&left.to_string(), "good").await;
    create_cluster(&app, "Stadtpark", &[member]).await;

    assert_eq!(
        sorted(numbers(&list(&app, "?irrigation.cluster=none").await)),
        ["T-NO-ROW", "T-NULL-CLUSTER"]
    );
    assert_eq!(
        numbers(&list(&app, "?irrigation.cluster=any").await),
        ["T-MEMBER"]
    );
}

#[tokio::test]
async fn two_clusters_are_either() {
    let app = spawn_app().await;
    let a = insert_tree(&app, NewTree::numbered("T-A")).await;
    let b = insert_tree(&app, NewTree::numbered("T-B")).await;
    let c = insert_tree(&app, NewTree::numbered("T-C")).await;
    insert_tree(&app, NewTree::numbered("T-NONE")).await;
    let cluster_a = create_cluster(&app, "Alsterufer", &[a]).await;
    let cluster_b = create_cluster(&app, "Bahnhofsviertel", &[b]).await;
    create_cluster(&app, "Campusallee", &[c]).await;

    let both = list(
        &app,
        &format!("?irrigation.cluster={cluster_a}&irrigation.cluster={cluster_b}"),
    )
    .await;
    assert_eq!(sorted(numbers(&both)), ["T-A", "T-B"]);
    assert_eq!(both["pagination"]["total_records"], 2);

    assert_eq!(
        sorted(numbers(
            &list(
                &app,
                &format!("?irrigation.cluster={cluster_a}&irrigation.cluster=none")
            )
            .await
        )),
        ["T-A", "T-NONE"]
    );
}

#[tokio::test]
async fn a_bad_cluster_value_is_400() {
    let app = spawn_app().await;

    let res = app.get("/api/v1/trees?irrigation.cluster=nowhere").await;

    assert_eq!(res.status(), 400);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["code"], "request.validation_failed");
}

#[tokio::test]
async fn sorting_by_status_and_cluster_is_complete_across_pages() {
    let app = spawn_app().await;
    let mut ids = Vec::new();
    for (number, status) in [
        ("T-01", Some("good")),
        ("T-02", None),
        ("T-03", Some("bad")),
        ("T-04", Some("unknown")),
        ("T-05", Some("moderate")),
        ("T-06", Some("just_watered")),
        ("T-07", None),
        ("T-08", Some("bad")),
    ] {
        let id = insert_tree(&app, NewTree::numbered(number)).await;
        if let Some(status) = status {
            app.set_watering_status(&id.to_string(), status).await;
        }
        ids.push(id);
    }
    create_cluster(&app, "Bahnhofsviertel", &[ids[0], ids[4]]).await;
    create_cluster(&app, "Alsterufer", &[ids[2], ids[6]]).await;

    let asc = all_pages(&app, "?sort=irrigation.watering_status&order=asc").await;
    assert_eq!(
        asc,
        [
            "T-03", "T-08", "T-05", "T-01", "T-06", "T-02", "T-04", "T-07"
        ]
    );
    let desc = all_pages(&app, "?sort=irrigation.watering_status&order=desc").await;
    // Unknown trees, with a row or without, stay last in both directions.
    assert_eq!(
        desc,
        [
            "T-06", "T-01", "T-05", "T-03", "T-08", "T-02", "T-04", "T-07"
        ]
    );

    let asc = all_pages(&app, "?sort=irrigation.cluster&order=asc").await;
    assert_eq!(
        asc,
        [
            "T-03", "T-07", "T-01", "T-05", "T-02", "T-04", "T-06", "T-08"
        ]
    );
    let desc = all_pages(&app, "?sort=irrigation.cluster&order=desc").await;
    assert_eq!(
        desc,
        [
            "T-01", "T-05", "T-03", "T-07", "T-02", "T-04", "T-06", "T-08"
        ]
    );
    let every: BTreeSet<&String> = desc.iter().collect();
    assert_eq!(every.len(), ids.len());
}

#[tokio::test]
async fn the_filter_of_an_inactive_irrigation_is_400() {
    let app = spawn_app().await;
    set_module(&app, ROOT_ORG_ID, "irrigation", true, false).await;

    let res = app
        .get("/api/v1/trees?irrigation.watering_status=bad")
        .await;
    assert_eq!(res.status(), 400);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["code"], "filter.inactive");

    let res = app.get("/api/v1/trees?sort=irrigation.cluster").await;
    assert_eq!(res.status(), 400);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["code"], "sort.inactive");

    let res = app.get("/api/v1/trees").await;
    assert_eq!(res.status(), 200);
}
