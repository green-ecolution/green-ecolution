//! What happens to clusters and tree states when the trees inventory deletes,
//! moves, edits or transfers a tree.

use std::sync::Arc;

use domain::Id;
use irrigation_domain::{
    cluster::{TreeClusterReader, TreeClusterWriter},
    tree_state::{TreeStateReader, TreeStateWriter},
    watering_status::WateringStatus,
};
use irrigation_server::infra::pg_tree_state::PgTreeStateRepository;
use serde_json::{Value, json};
use testkit::{TBZ_ORG_ID, TBZ_SUB_ORG_ID, TestApp, seed_transfer_orgs, set_module};
use uuid::Uuid;

use crate::helpers::{
    IrrigationFixtures, NewTree, StoredState, cluster_repository, create_prepared_sensor,
    insert_tree, join_cluster, spawn_app, stored_state,
};

async fn create_cluster(app: &TestApp, trees: &[Uuid], org: Uuid) -> String {
    let resp = app
        .post_json(
            "/api/v1/irrigation/clusters",
            &json!({
                "name": "Lebenszyklus",
                "address": "Am Testfeld 1",
                "description": "",
                "soil_condition": "Su3",
                "tree_ids": trees,
                "organization_id": org,
            }),
        )
        .await;
    assert_eq!(resp.status(), 201, "{}", resp.text().await.unwrap());
    resp.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn cluster(app: &TestApp, id: &str) -> Value {
    let resp = app.get(&format!("/api/v1/irrigation/clusters/{id}")).await;
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

fn member_ids(cluster: &Value) -> Vec<String> {
    cluster["trees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap().to_owned())
        .collect()
}

/// Southern and northern edge of the stored outline.
async fn boundary_latitudes(app: &TestApp, id: &str) -> Option<(f64, f64)> {
    let (south, north) = sqlx::query_as::<_, (Option<f64>, Option<f64>)>(
        "SELECT ST_YMin(boundary), ST_YMax(boundary) FROM irrigation_clusters WHERE id = $1::uuid",
    )
    .bind(id)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    south.zip(north)
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 0.001,
        "{what} should be ~{expected}, got {actual}"
    );
}

fn master_data(number: &str, species: &str, latitude: f64, longitude: f64) -> Value {
    json!({
        "species": species,
        "number": number,
        "planting_year": chrono::Datelike::year(&chrono::Utc::now()),
        "latitude": latitude,
        "longitude": longitude,
        "description": "Test",
    })
}

#[tokio::test]
async fn deleting_a_clustered_tree_recomputes_its_cluster() {
    let app = spawn_app().await;
    let gone = insert_tree(&app, NewTree::numbered("T-LC-DEL-1").at(53.50, 9.90)).await;
    let stays = insert_tree(&app, NewTree::numbered("T-LC-DEL-2").at(53.60, 10.10)).await;
    create_prepared_sensor(&app, "eui-lc-del").await;
    app.attach_sensor_to_tree("eui-lc-del", gone).await;
    app.set_watering_status(&gone.to_string(), "bad").await;
    let id = create_cluster(&app, &[gone, stays], testkit::ROOT_ORG_ID).await;
    let before = cluster(&app, &id).await;
    assert_eq!(before["watering_status"], "bad", "pre-condition");
    assert_near(before["latitude"].as_f64().unwrap(), 53.55, "centre");

    let resp = app.delete(&format!("/api/v1/trees/{gone}")).await;
    assert_eq!(resp.status(), 204);

    assert_eq!(stored_state(&app, gone).await, None, "the state went too");
    let after = cluster(&app, &id).await;
    assert_eq!(member_ids(&after), [stays.to_string()]);
    assert_near(after["latitude"].as_f64().unwrap(), 53.60, "centre");
    assert_near(after["longitude"].as_f64().unwrap(), 10.10, "centre");
    assert_eq!(
        after["watering_status"], "unknown",
        "no sensor-equipped tree is left to vote"
    );
    let (south, _) = boundary_latitudes(&app, &id).await.unwrap();
    assert!(
        south > 53.59,
        "the outline left the deleted tree, reaches {south}"
    );
}

#[tokio::test]
async fn with_irrigation_off_the_tree_leaves_its_cluster() {
    let app = spawn_app().await;
    seed_transfer_orgs(&app).await;
    let leaves = insert_tree(
        &app,
        NewTree::numbered("T-LC-OFF-1")
            .in_org(TBZ_ORG_ID)
            .at(53.50, 9.90),
    )
    .await;
    let stays = insert_tree(
        &app,
        NewTree::numbered("T-LC-OFF-2")
            .in_org(TBZ_ORG_ID)
            .at(53.60, 10.10),
    )
    .await;
    let id = create_cluster(&app, &[leaves, stays], TBZ_ORG_ID).await;
    app.set_watering_status(&leaves.to_string(), "moderate")
        .await;
    set_module(&app, TBZ_ORG_ID, "irrigation", true, false).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/trees/{leaves}/organization"),
            &json!({ "organization_id": TBZ_SUB_ORG_ID }),
        )
        .await;
    assert_eq!(resp.status(), 204, "{}", resp.text().await.unwrap());

    assert_eq!(
        stored_state(&app, leaves).await,
        Some(StoredState {
            cluster_id: None,
            watering_status: "moderate".into(),
            last_watered: None,
        }),
        "the tree leaves its cluster and keeps its status"
    );
    set_module(&app, TBZ_ORG_ID, "irrigation", true, true).await;
    let after = cluster(&app, &id).await;
    assert_eq!(member_ids(&after), [stays.to_string()]);
    assert_near(after["latitude"].as_f64().unwrap(), 53.60, "centre");
}

#[tokio::test]
async fn relocating_a_tree_moves_the_cluster_boundary() {
    let app = spawn_app().await;
    let tree = insert_tree(&app, NewTree::numbered("T-LC-POS").at(53.50, 9.90)).await;
    let id = create_cluster(&app, &[tree], testkit::ROOT_ORG_ID).await;
    let (_, north) = boundary_latitudes(&app, &id).await.unwrap();
    assert!(
        north < 53.51,
        "pre-condition: outline around 53.50, got {north}"
    );

    let resp = app
        .put_json(
            &format!("/api/v1/trees/{tree}"),
            &master_data("T-LC-POS", "Eiche", 53.60, 10.10),
        )
        .await;
    assert_eq!(resp.status(), 200);

    let after = cluster(&app, &id).await;
    assert_near(after["latitude"].as_f64().unwrap(), 53.60, "centre");
    assert_near(after["longitude"].as_f64().unwrap(), 10.10, "centre");
    let (south, _) = boundary_latitudes(&app, &id).await.unwrap();
    assert!(
        south > 53.59,
        "the outline follows the tree, reaches {south}"
    );
}

#[tokio::test]
async fn a_master_data_edit_keeps_the_status() {
    let app = spawn_app().await;
    let tree = insert_tree(&app, NewTree::numbered("T-LC-EDIT")).await;
    let id = create_cluster(&app, &[tree], testkit::ROOT_ORG_ID).await;
    create_prepared_sensor(&app, "eui-lc-edit").await;
    app.attach_sensor_to_tree("eui-lc-edit", tree).await;
    app.set_watering_status(&tree.to_string(), "bad").await;
    app.set_last_watered(&tree.to_string(), "2026-07-01 08:30:00+00")
        .await;
    let before = stored_state(&app, tree).await.unwrap();
    assert_eq!(before.watering_status, "bad", "pre-condition");

    let resp = app
        .put_json(
            &format!("/api/v1/trees/{tree}"),
            &master_data("T-LC-EDIT-2", "Linde", 54.79, 9.45),
        )
        .await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());

    assert_eq!(stored_state(&app, tree).await, Some(before));
    assert_eq!(member_ids(&cluster(&app, &id).await), [tree.to_string()]);
}

/// A handler holding a state it read before the tree joined a cluster.
#[tokio::test]
async fn a_status_write_keeps_a_membership_written_meanwhile() {
    let app = spawn_app().await;
    let tree = insert_tree(&app, NewTree::numbered("T-LC-RACE-1")).await;
    app.set_watering_status(&tree.to_string(), "good").await;
    let id = create_cluster(&app, &[], testkit::ROOT_ORG_ID).await;
    let states = PgTreeStateRepository::new(app.db_pool.clone());
    let mut stale = states
        .by_ids(&[Id::new(tree)])
        .await
        .unwrap()
        .pop()
        .unwrap();

    join_cluster(&app, &id, &tree.to_string()).await;
    let _ = stale.record_watering_status(WateringStatus::Bad);
    states.save_status(&stale).await.unwrap();

    let stored = stored_state(&app, tree).await.unwrap();
    assert_eq!(stored.watering_status, "bad");
    assert_eq!(stored.cluster_id.map(|c| c.to_string()), Some(id));
}

/// A handler holding the cluster it read before another tree joined.
#[tokio::test]
async fn a_cluster_write_without_members_keeps_a_membership_written_meanwhile() {
    let app = spawn_app().await;
    let first = insert_tree(&app, NewTree::numbered("T-LC-RACE-2")).await;
    let joins = insert_tree(&app, NewTree::numbered("T-LC-RACE-3")).await;
    let id = create_cluster(&app, &[first], testkit::ROOT_ORG_ID).await;
    let clusters = Arc::new(cluster_repository(&app));
    let mut stale = clusters
        .by_id(Id::new(Uuid::parse_str(&id).unwrap()))
        .await
        .unwrap();

    join_cluster(&app, &id, &joins.to_string()).await;
    stale.recalculate_watering_status(&[WateringStatus::Bad]);
    clusters.save_without_members(&stale).await.unwrap();

    let after = cluster(&app, &id).await;
    assert_eq!(after["watering_status"], "bad");
    let mut members = member_ids(&after);
    members.sort();
    let mut expected = vec![first.to_string(), joins.to_string()];
    expected.sort();
    assert_eq!(members, expected);
}
