use serde_json::{Value, json};
use testkit::{ROOT_ORG_ID, TestApp, child_org, set_module};
use uuid::Uuid;

use crate::helpers::{IrrigationFixtures, NewTree, insert_tree, spawn_app};

async fn states_by_ids(app: &TestApp, ids: &[Uuid]) -> Value {
    let res = app
        .post_json("/api/v1/irrigation/trees/states", &json!({ "ids": ids }))
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    res.json().await.unwrap()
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

#[tokio::test]
async fn states_answer_unknown_for_a_tree_without_row() {
    let app = spawn_app().await;
    let bare = insert_tree(&app, NewTree::numbered("T-BARE")).await;
    let tended = insert_tree(&app, NewTree::numbered("T-TENDED")).await;
    let cluster = create_cluster(&app, "Stadtpark", &[tended]).await;
    app.set_watering_status(&tended.to_string(), "bad").await;
    app.set_last_watered(&tended.to_string(), "2026-03-20T08:00:00Z")
        .await;

    let body = states_by_ids(&app, &[bare, tended]).await;

    assert_eq!(
        body[bare.to_string()],
        json!({
            "watering_status": "unknown",
            "last_watered": null,
            "cluster_id": null,
            "cluster_name": null,
        })
    );
    let state = &body[tended.to_string()];
    assert_eq!(state["watering_status"], "bad");
    assert_eq!(state["last_watered"], "2026-03-20T08:00:00+00:00");
    assert_eq!(state["cluster_id"], cluster.as_str());
    assert_eq!(state["cluster_name"], "Stadtpark");
}

#[tokio::test]
async fn states_leave_out_trees_where_irrigation_is_off() {
    let app = spawn_app().await;
    let sub_unit = child_org(&app, "Bezirk Nord", ROOT_ORG_ID).await;
    set_module(&app, sub_unit, "irrigation", false, false).await;
    let active = insert_tree(&app, NewTree::numbered("T-ON")).await;
    let inactive = insert_tree(&app, NewTree::numbered("T-OFF").in_org(sub_unit)).await;
    app.set_watering_status(&inactive.to_string(), "bad").await;

    let body = states_by_ids(&app, &[active, inactive]).await;

    assert_eq!(body.as_object().unwrap().len(), 1);
    assert!(body.get(active.to_string()).is_some());
}

#[tokio::test]
async fn states_in_a_bbox_take_one_request() {
    let app = spawn_app().await;
    let inside = insert_tree(&app, NewTree::numbered("T-IN").at(54.79, 9.45)).await;
    let watered = insert_tree(&app, NewTree::numbered("T-WATERED").at(54.795, 9.44)).await;
    insert_tree(&app, NewTree::numbered("T-OUT").at(10.0, 10.0)).await;
    app.set_watering_status(&watered.to_string(), "just_watered")
        .await;

    let res = app
        .get("/api/v1/irrigation/trees/states?bbox=54.7,9.4,54.8,9.5")
        .await;
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();

    assert_eq!(body.as_object().unwrap().len(), 2);
    assert_eq!(body[inside.to_string()]["watering_status"], "unknown");
    assert_eq!(body[watered.to_string()]["watering_status"], "just_watered");

    let res = app.get("/api/v1/irrigation/trees/states?bbox=1,2,3").await;
    assert_eq!(res.status(), 400);
}

#[tokio::test]
async fn a_thousand_and_one_ids_are_400() {
    let app = spawn_app().await;
    let ids: Vec<Uuid> = (0..1001).map(|_| Uuid::new_v4()).collect();

    let res = app
        .post_json("/api/v1/irrigation/trees/states", &json!({ "ids": ids }))
        .await;

    assert_eq!(res.status(), 400);
}
