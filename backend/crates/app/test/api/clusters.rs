use crate::helpers::IrrigationFixtures;
use chrono::{Duration, Utc};
use domain::{Id, organization::Organization};
use irrigation_domain::cluster::TreeClusterReader;
use irrigation_server::infra::pg_cluster::PgTreeClusterRepository;

use crate::helpers::spawn_app;

#[tokio::test]
async fn list_clusters_returns_200() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/clusters").await;

    assert_eq!(response.status().as_u16(), 200);
}

#[tokio::test]
async fn list_clusters_returns_empty_list() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/clusters").await;
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["data"].as_array().unwrap().len(), 0);
    assert_eq!(body["pagination"]["total_records"], 0);
}

#[tokio::test]
async fn get_clusters_returns_404_for_nonexistent_id() {
    let app = spawn_app().await;

    let response = app
        .get(&format!("/api/v1/clusters/{}", uuid::Uuid::now_v7()))
        .await;

    assert_eq!(response.status().as_u16(), 404);
}

#[tokio::test]
async fn create_cluster_returns_201() {
    let app = spawn_app().await;

    let body = serde_json::json!({
        "name": "Stadtpark",
        "address": "Parkweg 1",
        "description": "Cluster im Stadtpark",
        "soil_condition": "Su3",
        "tree_ids": []
    });

    let response = app.post_json("/api/v1/clusters", &body).await;

    assert_eq!(response.status().as_u16(), 201);

    let cluster: serde_json::Value = response.json().await.unwrap();
    assert_eq!(cluster["name"], "Stadtpark");
    assert_eq!(cluster["address"], "Parkweg 1");
    assert_eq!(cluster["soil_condition"], "Su3");
    assert_eq!(cluster["trees"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn create_cluster_with_trees_links_them() {
    let app = spawn_app().await;

    let tree_id = uuid::Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
        VALUES ($1, 2020, 'Eiche', 'T-001', 53.55, 9.99, ST_SetSRID(ST_MakePoint(9.99, 53.55), 4326), 'Test', '01980000-0000-7000-8000-000000000001')"#,
        tree_id,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    let body = serde_json::json!({
        "name": "Stadtpark",
        "address": "Parkweg 1",
        "description": "Cluster mit Baum",
        "soil_condition": "Lu",
        "tree_ids": [tree_id]
    });

    let response = app.post_json("/api/v1/clusters", &body).await;

    assert_eq!(response.status().as_u16(), 201);

    let cluster: serde_json::Value = response.json().await.unwrap();
    assert_eq!(cluster["trees"].as_array().unwrap().len(), 1);
    assert_eq!(cluster["trees"][0]["id"], tree_id.to_string());
}

#[tokio::test]
async fn get_cluster_returns_full_response() {
    let app = spawn_app().await;

    let body = serde_json::json!({
        "name": "Marktplatz",
        "address": "Markt 1",
        "description": "Cluster am Markt",
        "soil_condition": "Tt",
        "tree_ids": []
    });

    let create_resp = app.post_json("/api/v1/clusters", &body).await;
    let created: serde_json::Value = create_resp.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    let response = app.get(&format!("/api/v1/clusters/{}", id)).await;

    assert_eq!(response.status().as_u16(), 200);

    let cluster: serde_json::Value = response.json().await.unwrap();
    assert_eq!(cluster["name"], "Marktplatz");
    assert_eq!(cluster["description"], "Cluster am Markt");
}

#[tokio::test]
async fn update_cluster_changes_name() {
    let app = spawn_app().await;

    let body = serde_json::json!({
        "name": "Alt",
        "address": "Strasse 1",
        "description": "Beschreibung",
        "soil_condition": "Su3",
        "tree_ids": []
    });

    let create_resp = app.post_json("/api/v1/clusters", &body).await;
    let created: serde_json::Value = create_resp.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    let update_body = serde_json::json!({
        "name": "Neu",
        "address": "Strasse 1",
        "description": "Beschreibung",
        "soil_condition": "Su3",
        "tree_ids": []
    });

    let response = app
        .put_json(&format!("/api/v1/clusters/{}", id), &update_body)
        .await;

    assert_eq!(response.status().as_u16(), 200);

    let cluster: serde_json::Value = response.json().await.unwrap();
    assert_eq!(cluster["name"], "Neu");
}

#[tokio::test]
async fn delete_cluster_returns_204() {
    let app = spawn_app().await;

    let body = serde_json::json!({
        "name": "Loeschen",
        "address": "Weg 1",
        "description": "Wird geloescht",
        "soil_condition": "Uu",
        "tree_ids": []
    });

    let create_resp = app.post_json("/api/v1/clusters", &body).await;
    let created: serde_json::Value = create_resp.json().await.unwrap();
    let id = created["id"].as_str().unwrap();

    let response = app.delete(&format!("/api/v1/clusters/{}", id)).await;
    assert_eq!(response.status().as_u16(), 204);

    let get_resp = app.get(&format!("/api/v1/clusters/{}", id)).await;
    assert_eq!(get_resp.status().as_u16(), 404);
}

#[tokio::test]
async fn delete_cluster_unlinks_trees_and_keeps_them_alive() {
    let app = spawn_app().await;

    let tree_1 = uuid::Uuid::now_v7();
    let tree_2 = uuid::Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
        VALUES
            ($1, 2020, 'Eiche', 'T-DEL-1', 53.55, 9.99, ST_SetSRID(ST_MakePoint(9.99, 53.55), 4326), 'A', '01980000-0000-7000-8000-000000000001'),
            ($2, 2021, 'Linde', 'T-DEL-2', 53.56, 9.98, ST_SetSRID(ST_MakePoint(9.98, 53.56), 4326), 'B', '01980000-0000-7000-8000-000000000001')"#,
        tree_1,
        tree_2,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    let tree_ids: Vec<uuid::Uuid> = sqlx::query_scalar!(
        "SELECT id FROM trees WHERE number IN ('T-DEL-1', 'T-DEL-2') ORDER BY number"
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(tree_ids.len(), 2);

    let body = serde_json::json!({
        "name": "Cluster mit Baeumen",
        "address": "Allee 1",
        "description": "Wird geloescht, Baeume bleiben",
        "soil_condition": "Lu",
        "tree_ids": tree_ids,
    });

    let create_resp = app.post_json("/api/v1/clusters", &body).await;
    let created: serde_json::Value = create_resp.json().await.unwrap();
    let cluster_id = created["id"].as_str().unwrap();

    let response = app
        .delete(&format!("/api/v1/clusters/{}", cluster_id))
        .await;
    assert_eq!(response.status().as_u16(), 204);

    let remaining: Vec<(uuid::Uuid, Option<uuid::Uuid>)> = sqlx::query_as(
        "SELECT id, tree_cluster_id FROM trees WHERE number IN ('T-DEL-1', 'T-DEL-2') ORDER BY number",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();

    assert_eq!(remaining.len(), 2, "trees must survive cluster delete");
    for (_id, cluster) in &remaining {
        assert!(
            cluster.is_none(),
            "tree_cluster_id must be cleared after cluster delete"
        );
    }
}

#[tokio::test]
async fn list_clusters_respects_pagination() {
    let app = spawn_app().await;

    for i in 1..=5 {
        let body = serde_json::json!({
            "name": format!("Cluster {}", i),
            "address": format!("Adresse {}", i),
            "description": "Test",
            "soil_condition": "Su3",
            "tree_ids": []
        });
        app.post_json("/api/v1/clusters", &body).await;
    }

    let response = app.get("/api/v1/clusters?page=1&per_page=2").await;
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["data"].as_array().unwrap().len(), 2);
    assert_eq!(body["pagination"]["total_records"], 5);
    assert_eq!(body["pagination"]["current_page"], 1);
    assert_eq!(body["pagination"]["total_pages"], 3);
    assert!(body["pagination"]["next_page"].as_u64().is_some());
}

// -- Event handler integration tests --

async fn insert_tree_at(app: &testkit::TestApp, lat: f64, lng: f64, number: &str) -> uuid::Uuid {
    let id = uuid::Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
        VALUES ($1, 2020, 'Eiche', $2, $3, $4, ST_SetSRID(ST_MakePoint($4, $3), 4326), 'Test', '01980000-0000-7000-8000-000000000001')"#,
        id,
        number,
        lat,
        lng,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    id
}

async fn insert_region_covering(
    app: &testkit::TestApp,
    name: &str,
    lat: f64,
    lng: f64,
) -> uuid::Uuid {
    let wkt = format!(
        "MULTIPOLYGON((({} {}, {} {}, {} {}, {} {}, {} {})))",
        lng - 0.01,
        lat - 0.01,
        lng + 0.01,
        lat - 0.01,
        lng + 0.01,
        lat + 0.01,
        lng - 0.01,
        lat + 0.01,
        lng - 0.01,
        lat - 0.01,
    );
    let id = uuid::Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO regions (id, name, geometry)
        VALUES ($1, $2, ST_SetSRID(ST_GeomFromText($3), 4326))"#,
        id,
        name,
        wkt,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    id
}

#[tokio::test]
async fn create_cluster_with_trees_computes_center_point() {
    let app = spawn_app().await;

    let tree_id = insert_tree_at(&app, 53.55, 9.99, "T-CENTER").await;

    let body = serde_json::json!({
        "name": "Center Test",
        "address": "Testweg",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [tree_id]
    });

    let response = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(response.status().as_u16(), 201);

    let cluster: serde_json::Value = response.json().await.unwrap();
    let id = cluster["id"].as_str().unwrap();

    // Fetch again to see the recalculated values
    let get_resp = app.get(&format!("/api/v1/clusters/{}", id)).await;
    let cluster: serde_json::Value = get_resp.json().await.unwrap();

    let lat = cluster["latitude"].as_f64().unwrap();
    let lng = cluster["longitude"].as_f64().unwrap();
    assert!((lat - 53.55).abs() < 0.001);
    assert!((lng - 9.99).abs() < 0.001);
}

#[tokio::test]
async fn create_cluster_with_trees_persists_geometry_column() {
    let app = spawn_app().await;

    let tree_id = insert_tree_at(&app, 53.55, 9.99, "T-GEOM").await;

    let body = serde_json::json!({
        "name": "Geometry Test",
        "address": "Testweg",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [tree_id]
    });

    let response = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(response.status().as_u16(), 201);

    let cluster: serde_json::Value = response.json().await.unwrap();
    let id = uuid::Uuid::parse_str(cluster["id"].as_str().unwrap()).unwrap();

    let row = sqlx::query!(
        r#"SELECT ST_X(geometry)::float8 AS "x: f64", ST_Y(geometry)::float8 AS "y: f64"
           FROM tree_clusters WHERE id = $1"#,
        id,
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();

    let x = row
        .x
        .expect("geometry column should be populated, not NULL");
    let y = row
        .y
        .expect("geometry column should be populated, not NULL");
    assert!(
        (y - 53.55).abs() < 0.001,
        "geometry latitude should be ~53.55, got {y}"
    );
    assert!(
        (x - 9.99).abs() < 0.001,
        "geometry longitude should be ~9.99, got {x}"
    );
}

#[tokio::test]
async fn create_cluster_with_trees_assigns_region() {
    let app = spawn_app().await;

    let _region_id = insert_region_covering(&app, "Altstadt", 53.55, 9.99).await;
    let tree_id = insert_tree_at(&app, 53.55, 9.99, "T-REGION").await;

    let body = serde_json::json!({
        "name": "Region Test",
        "address": "Regionweg",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [tree_id]
    });

    let response = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(response.status().as_u16(), 201);

    let cluster: serde_json::Value = response.json().await.unwrap();
    let id = cluster["id"].as_str().unwrap();

    let get_resp = app.get(&format!("/api/v1/clusters/{}", id)).await;
    let cluster: serde_json::Value = get_resp.json().await.unwrap();

    assert!(cluster["region"].is_object(), "region should be assigned");
    assert_eq!(cluster["region"]["name"], "Altstadt");
}

#[tokio::test]
async fn tree_create_triggers_cluster_recalculation() {
    let app = spawn_app().await;

    // Create empty cluster
    let cluster_body = serde_json::json!({
        "name": "Recalc Test",
        "address": "Test",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": []
    });
    let cluster_resp = app.post_json("/api/v1/clusters", &cluster_body).await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    let cluster_id = cluster["id"].as_str().unwrap();

    // Cluster should have no coordinates yet
    assert_eq!(cluster["latitude"].as_f64().unwrap(), 0.0);

    // Create tree linked to cluster via API → triggers TreeCreated event
    let tree_body = serde_json::json!({
        "species": "Buche",
        "number": "T-RECALC",
        "planting_year": 2020,
        "latitude": 53.56,
        "longitude": 10.01,
        "description": "Test",
        "tree_cluster_id": cluster_id
    });
    let tree_resp = app.post_json("/api/v1/trees", &tree_body).await;
    assert_eq!(tree_resp.status().as_u16(), 201);

    // Cluster should now have coordinates from the tree
    let get_resp = app.get(&format!("/api/v1/clusters/{}", cluster_id)).await;
    let cluster: serde_json::Value = get_resp.json().await.unwrap();

    let lat = cluster["latitude"].as_f64().unwrap();
    let lng = cluster["longitude"].as_f64().unwrap();
    assert!(
        (lat - 53.56).abs() < 0.001,
        "latitude should be ~53.56, got {lat}"
    );
    assert!(
        (lng - 10.01).abs() < 0.001,
        "longitude should be ~10.01, got {lng}"
    );
}

#[tokio::test]
async fn tree_create_triggers_region_assignment() {
    let app = spawn_app().await;

    insert_region_covering(&app, "Neustadt", 53.56, 10.01).await;

    // Create empty cluster
    let cluster_body = serde_json::json!({
        "name": "Region Assign",
        "address": "Test",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": []
    });
    let cluster_resp = app.post_json("/api/v1/clusters", &cluster_body).await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    let cluster_id = cluster["id"].as_str().unwrap();

    // No region yet
    assert!(cluster["region"].is_null());

    // Create tree inside Neustadt region → TreeCreated → recalc → region assigned
    let tree_body = serde_json::json!({
        "species": "Ahorn",
        "number": "T-ASSIGN",
        "planting_year": 2019,
        "latitude": 53.56,
        "longitude": 10.01,
        "description": "Test",
        "tree_cluster_id": cluster_id
    });
    app.post_json("/api/v1/trees", &tree_body).await;

    let get_resp = app.get(&format!("/api/v1/clusters/{}", cluster_id)).await;
    let cluster: serde_json::Value = get_resp.json().await.unwrap();

    assert!(
        cluster["region"].is_object(),
        "region should be assigned after tree creation"
    );
    assert_eq!(cluster["region"]["name"], "Neustadt");
}

#[tokio::test]
async fn tree_delete_triggers_cluster_coordinate_reset() {
    let app = spawn_app().await;

    // Create cluster with one tree
    let tree_id = insert_tree_at(&app, 53.55, 9.99, "T-DELRESET").await;

    let cluster_body = serde_json::json!({
        "name": "Delete Reset",
        "address": "Test",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [tree_id]
    });
    let cluster_resp = app.post_json("/api/v1/clusters", &cluster_body).await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    let cluster_id = cluster["id"].as_str().unwrap();

    // Verify cluster has coordinates
    let get_resp = app.get(&format!("/api/v1/clusters/{}", cluster_id)).await;
    let cluster: serde_json::Value = get_resp.json().await.unwrap();
    assert!((cluster["latitude"].as_f64().unwrap() - 53.55).abs() < 0.001);

    // Delete the tree → TreeDeleted event → recalc → no trees → coordinates reset
    app.delete(&format!("/api/v1/trees/{}", tree_id)).await;

    let get_resp = app.get(&format!("/api/v1/clusters/{}", cluster_id)).await;
    let cluster: serde_json::Value = get_resp.json().await.unwrap();

    // With no trees, center_point fails gracefully → coordinates = 0.0
    assert_eq!(cluster["latitude"].as_f64().unwrap(), 0.0);
    assert_eq!(cluster["longitude"].as_f64().unwrap(), 0.0);
}

#[tokio::test]
async fn tree_move_to_other_cluster_recalculates_both() {
    let app = spawn_app().await;

    // Create two clusters, each with one tree
    let tree_a_id = insert_tree_at(&app, 53.50, 9.90, "T-MOVE-A").await;
    let tree_b_id = insert_tree_at(&app, 53.60, 10.10, "T-MOVE-B").await;

    let cluster_a_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Cluster A",
                "address": "A",
                "description": "A",
                "soil_condition": "Su3",
                "tree_ids": [tree_a_id]
            }),
        )
        .await;
    let cluster_a: serde_json::Value = cluster_a_resp.json().await.unwrap();
    let cluster_a_id = cluster_a["id"].as_str().unwrap();

    let cluster_b_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Cluster B",
                "address": "B",
                "description": "B",
                "soil_condition": "Su3",
                "tree_ids": [tree_b_id]
            }),
        )
        .await;
    let cluster_b: serde_json::Value = cluster_b_resp.json().await.unwrap();
    let cluster_b_id = cluster_b["id"].as_str().unwrap();

    // Verify initial state: both clusters have coordinates from their trees
    let a = app.get(&format!("/api/v1/clusters/{}", cluster_a_id)).await;
    let a_body: serde_json::Value = a.json().await.unwrap();
    assert!((a_body["latitude"].as_f64().unwrap() - 53.50).abs() < 0.001);

    // Move tree_a from cluster A to cluster B via tree update
    let update_body = serde_json::json!({
        "species": "Eiche",
        "number": "T-MOVE-A",
        "planting_year": 2020,
        "latitude": 53.50,
        "longitude": 9.90,
        "description": "Test",
        "tree_cluster_id": cluster_b_id
    });
    let update_resp = app
        .put_json(&format!("/api/v1/trees/{}", tree_a_id), &update_body)
        .await;
    assert_eq!(update_resp.status().as_u16(), 200);

    // Cluster A: no more trees → coordinates reset
    let a_after = app.get(&format!("/api/v1/clusters/{}", cluster_a_id)).await;
    let a_after_body: serde_json::Value = a_after.json().await.unwrap();
    assert_eq!(
        a_after_body["latitude"].as_f64().unwrap(),
        0.0,
        "Cluster A should have no coordinates after losing its tree"
    );

    // Cluster B: now has two trees → center recalculated
    let b_after = app.get(&format!("/api/v1/clusters/{}", cluster_b_id)).await;
    let b_after_body: serde_json::Value = b_after.json().await.unwrap();
    let b_lat = b_after_body["latitude"].as_f64().unwrap();
    // Center of (53.50, 9.90) and (53.60, 10.10) is roughly (53.55, 10.00)
    assert!(
        (b_lat - 53.55).abs() < 0.01,
        "Cluster B center should be ~53.55, got {b_lat}"
    );
}

#[tokio::test]
async fn cluster_update_tree_ids_recalculates_center() {
    let app = spawn_app().await;

    // Create cluster with two trees at different positions
    let tree1_id = insert_tree_at(&app, 53.50, 9.90, "T-REM-1").await;
    let tree2_id = insert_tree_at(&app, 53.60, 10.10, "T-REM-2").await;

    let cluster_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Remove Test",
                "address": "X",
                "description": "X",
                "soil_condition": "Su3",
                "tree_ids": [tree1_id, tree2_id]
            }),
        )
        .await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    let cluster_id = cluster["id"].as_str().unwrap();

    // Center should be ~(53.55, 10.0) with both trees
    let before = app.get(&format!("/api/v1/clusters/{}", cluster_id)).await;
    let before_body: serde_json::Value = before.json().await.unwrap();
    let before_lat = before_body["latitude"].as_f64().unwrap();
    assert!((before_lat - 53.55).abs() < 0.01);

    // Remove tree1 via cluster update → only tree2 remains
    let update_body = serde_json::json!({
        "name": "Remove Test",
        "address": "X",
        "description": "X",
        "soil_condition": "Su3",
        "tree_ids": [tree2_id]
    });
    app.put_json(&format!("/api/v1/clusters/{}", cluster_id), &update_body)
        .await;

    // Center should now be at tree2's position (53.60, 10.10)
    let after = app.get(&format!("/api/v1/clusters/{}", cluster_id)).await;
    let after_body: serde_json::Value = after.json().await.unwrap();
    let after_lat = after_body["latitude"].as_f64().unwrap();
    assert!(
        (after_lat - 53.60).abs() < 0.01,
        "Center should shift to remaining tree at 53.60, got {after_lat}"
    );
}

#[tokio::test]
async fn cluster_update_stealing_tree_recalculates_source_cluster() {
    let app = spawn_app().await;

    let tree_a_id = insert_tree_at(&app, 53.50, 9.90, "T-STEAL-A").await;
    let tree_b_id = insert_tree_at(&app, 53.60, 10.10, "T-STEAL-B").await;

    let cluster_a_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Steal Source",
                "address": "A",
                "description": "A",
                "soil_condition": "Su3",
                "tree_ids": [tree_a_id]
            }),
        )
        .await;
    let cluster_a: serde_json::Value = cluster_a_resp.json().await.unwrap();
    let cluster_a_id = cluster_a["id"].as_str().unwrap();

    let cluster_b_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Steal Target",
                "address": "B",
                "description": "B",
                "soil_condition": "Su3",
                "tree_ids": [tree_b_id]
            }),
        )
        .await;
    let cluster_b: serde_json::Value = cluster_b_resp.json().await.unwrap();
    let cluster_b_id = cluster_b["id"].as_str().unwrap();

    // Pull tree_a into cluster B via cluster update (steals it from A)
    let update_body = serde_json::json!({
        "name": "Steal Target",
        "address": "B",
        "description": "B",
        "soil_condition": "Su3",
        "tree_ids": [tree_b_id, tree_a_id]
    });
    let update_resp = app
        .put_json(&format!("/api/v1/clusters/{}", cluster_b_id), &update_body)
        .await;
    assert_eq!(update_resp.status().as_u16(), 200);

    // Source cluster A lost its only tree → coordinates must be reset
    let a_after = app.get(&format!("/api/v1/clusters/{}", cluster_a_id)).await;
    let a_after_body: serde_json::Value = a_after.json().await.unwrap();
    assert_eq!(
        a_after_body["latitude"].as_f64().unwrap(),
        0.0,
        "source cluster must be recalculated after its tree was pulled away"
    );

    // Target cluster B now holds both trees → center between them
    let b_after = app.get(&format!("/api/v1/clusters/{}", cluster_b_id)).await;
    let b_after_body: serde_json::Value = b_after.json().await.unwrap();
    let b_lat = b_after_body["latitude"].as_f64().unwrap();
    assert!(
        (b_lat - 53.55).abs() < 0.01,
        "target cluster center should be ~53.55, got {b_lat}"
    );
}

#[tokio::test]
async fn cluster_create_stealing_tree_recalculates_source_cluster() {
    let app = spawn_app().await;

    let tree_id = insert_tree_at(&app, 53.50, 9.90, "T-STEAL-C").await;

    let source_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Create Steal Source",
                "address": "A",
                "description": "A",
                "soil_condition": "Su3",
                "tree_ids": [tree_id]
            }),
        )
        .await;
    let source: serde_json::Value = source_resp.json().await.unwrap();
    let source_id = source["id"].as_str().unwrap();

    // Creating a new cluster with the same tree steals it from the source
    let create_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Create Steal Target",
                "address": "B",
                "description": "B",
                "soil_condition": "Su3",
                "tree_ids": [tree_id]
            }),
        )
        .await;
    assert_eq!(create_resp.status().as_u16(), 201);

    let source_after = app.get(&format!("/api/v1/clusters/{}", source_id)).await;
    let source_after_body: serde_json::Value = source_after.json().await.unwrap();
    assert_eq!(
        source_after_body["latitude"].as_f64().unwrap(),
        0.0,
        "source cluster must be recalculated after its tree was pulled away on create"
    );
}

// -- ClusterStatusAggregator (sensor-equipped tree status → cluster status) --

async fn insert_sensor(app: &testkit::TestApp, id: &str) {
    let model_id = app.ecodrizzler_model_id().await;
    sqlx::query!(
        r#"INSERT INTO sensors (id, activated_at, type, model_id, organization_id)
        VALUES ($1, NOW(), 'lorawan', $2, '01980000-0000-7000-8000-000000000001')"#,
        id,
        model_id,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO sensor_lorawan (id, serial_number, dev_eui, app_eui, app_key)
        VALUES ($1, '', '', '', '')"#,
        id,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

async fn insert_tree_with(
    app: &testkit::TestApp,
    number: &str,
    sensor_id: Option<&str>,
    watering_status: &str,
) -> uuid::Uuid {
    let id = uuid::Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude,
                              geometry, description, watering_status, organization_id)
        VALUES ($1, 2020, 'Eiche', $2, 53.55, 9.99,
                ST_SetSRID(ST_MakePoint(9.99, 53.55), 4326), 'Test',
                $3::text::watering_status, '01980000-0000-7000-8000-000000000001')"#,
        id,
        number,
        watering_status,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    if let Some(sensor_id) = sensor_id {
        app.attach_sensor_to_tree(sensor_id, id).await;
    }
    id
}

#[tokio::test]
async fn cluster_status_takes_majority_among_sensor_equipped_trees() {
    let app = spawn_app().await;

    insert_sensor(&app, "s-good-1").await;
    insert_sensor(&app, "s-good-2").await;
    insert_sensor(&app, "s-bad-1").await;
    let t_good_1 = insert_tree_with(&app, "T-AG-1", Some("s-good-1"), "good").await;
    let t_good_2 = insert_tree_with(&app, "T-AG-2", Some("s-good-2"), "good").await;
    let t_bad = insert_tree_with(&app, "T-AG-3", Some("s-bad-1"), "bad").await;
    let t_sensorless = insert_tree_with(&app, "T-AG-4", None, "bad").await;

    let body = serde_json::json!({
        "name": "Status Aggregator",
        "address": "Test",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [t_good_1, t_good_2, t_bad, t_sensorless],
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    let cluster: serde_json::Value = resp.json().await.unwrap();
    let cid = cluster["id"].as_str().unwrap();

    let after = app.get(&format!("/api/v1/clusters/{}", cid)).await;
    let after: serde_json::Value = after.json().await.unwrap();
    assert_eq!(
        after["watering_status"], "good",
        "majority among sensor-equipped trees is good (2/3); sensorless tree must be ignored"
    );
}

#[tokio::test]
async fn cluster_status_is_unknown_with_only_sensorless_trees() {
    let app = spawn_app().await;

    let t1 = insert_tree_with(&app, "T-NS-1", None, "good").await;
    let t2 = insert_tree_with(&app, "T-NS-2", None, "bad").await;

    let body = serde_json::json!({
        "name": "Sensorless Cluster",
        "address": "Test",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [t1, t2],
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    let cluster: serde_json::Value = resp.json().await.unwrap();
    let cid = cluster["id"].as_str().unwrap();

    let after = app.get(&format!("/api/v1/clusters/{}", cid)).await;
    let after: serde_json::Value = after.json().await.unwrap();
    assert_eq!(after["watering_status"], "unknown");
}

#[tokio::test]
async fn attaching_sensor_to_tree_recalculates_cluster_status() {
    let app = spawn_app().await;

    insert_sensor(&app, "s-attach").await;
    let tree_id = insert_tree_with(&app, "T-ATT", None, "good").await;

    let cluster_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Attach Test",
                "address": "Test",
                "description": "Test",
                "soil_condition": "Su3",
                "tree_ids": [tree_id],
            }),
        )
        .await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    let cid = cluster["id"].as_str().unwrap();

    let before = app.get(&format!("/api/v1/clusters/{}", cid)).await;
    let before: serde_json::Value = before.json().await.unwrap();
    assert_eq!(
        before["watering_status"], "unknown",
        "no sensor-equipped trees yet"
    );

    let update = serde_json::json!({
        "species": "Eiche",
        "number": "T-ATT",
        "planting_year": 2020,
        "latitude": 53.55,
        "longitude": 9.99,
        "description": "Test",
        "tree_cluster_id": cid,
        "sensor_id": "s-attach",
    });
    let upd = app
        .put_json(&format!("/api/v1/trees/{}", tree_id), &update)
        .await;
    assert_eq!(upd.status().as_u16(), 200);

    let after = app.get(&format!("/api/v1/clusters/{}", cid)).await;
    let after: serde_json::Value = after.json().await.unwrap();
    assert_eq!(
        after["watering_status"], "good",
        "after sensor attach, the now-counted tree status drives cluster status"
    );
}

#[tokio::test]
async fn list_cluster_markers_returns_empty_when_none_exist() {
    let app = spawn_app().await;
    let resp = app.get("/api/v1/clusters/markers").await;
    assert_eq!(resp.status().as_u16(), 200);
    let json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(json["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn list_cluster_markers_excludes_clusters_without_centroid() {
    let app = spawn_app().await;

    let cluster_body = serde_json::json!({
        "name": "Empty Park",
        "address": "Nowhere 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [],
    });
    let resp = app.post_json("/api/v1/clusters", &cluster_body).await;
    assert_eq!(resp.status().as_u16(), 201);

    let resp = app.get("/api/v1/clusters/markers").await;
    let json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(json["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn list_cluster_markers_includes_cluster_with_trees() {
    let app = spawn_app().await;

    let cluster_body = serde_json::json!({
        "name": "Stadtpark",
        "address": "Parkweg 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [],
    });
    let cluster_resp = app.post_json("/api/v1/clusters", &cluster_body).await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    let cluster_id = cluster["id"].as_str().unwrap();

    let tree_body = serde_json::json!({
        "species": "Eiche",
        "number": "T-CL-001",
        "planting_year": 2020,
        "latitude": 54.79,
        "longitude": 9.44,
        "description": "x",
        "tree_cluster_id": cluster_id
    });
    let resp = app.post_json("/api/v1/trees", &tree_body).await;
    assert_eq!(resp.status().as_u16(), 201);

    let resp = app.get("/api/v1/clusters/markers").await;
    let json: serde_json::Value = resp.json().await.unwrap();
    let data = json["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["name"], "Stadtpark");
    assert_eq!(data[0]["tree_count"], 1);
}

/// Creates an empty cluster in the root organization.
pub async fn create_cluster(app: &testkit::TestApp) -> uuid::Uuid {
    create_cluster_named(app, "Testcluster")
        .await
        .parse()
        .unwrap()
}

async fn create_cluster_named(app: &testkit::TestApp, name: &str) -> String {
    let body = serde_json::json!({
        "name": name,
        "address": "Parkweg 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": []
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(resp.status().as_u16(), 201);
    let cluster: serde_json::Value = resp.json().await.unwrap();
    cluster["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn list_clusters_filters_by_watering_status() {
    let app = spawn_app().await;
    create_cluster_named(&app, "Cluster A").await;
    create_cluster_named(&app, "Cluster B").await;

    // freshly created clusters have status "unknown"
    let response = app.get("/api/v1/clusters?watering_status=unknown").await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 2);

    let response = app.get("/api/v1/clusters?watering_status=good").await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn list_clusters_accepts_repeated_watering_statuses() {
    let app = spawn_app().await;
    create_cluster_named(&app, "Cluster A").await;

    let response = app
        .get("/api/v1/clusters?watering_status=good&watering_status=unknown")
        .await;

    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn list_clusters_filters_by_region() {
    let app = spawn_app().await;
    let cluster_a = create_cluster_named(&app, "Cluster A").await;
    create_cluster_named(&app, "Cluster B").await;

    // Region assignment normally happens via spatial lookup; set it directly
    // to keep the test deterministic.
    let region_id = uuid::Uuid::now_v7();
    sqlx::query("INSERT INTO regions (id, name) VALUES ($1, $2)")
        .bind(region_id)
        .bind("Mürwik")
        .execute(&app.db_pool)
        .await
        .unwrap();
    sqlx::query("UPDATE tree_clusters SET region_id = $1 WHERE id = $2")
        .bind(region_id)
        .bind(uuid::Uuid::parse_str(&cluster_a).unwrap())
        .execute(&app.db_pool)
        .await
        .unwrap();

    let response = app
        .get(&format!("/api/v1/clusters?region={region_id}"))
        .await;
    let body: serde_json::Value = response.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["name"], "Cluster A");

    let other = uuid::Uuid::now_v7();
    let response = app.get(&format!("/api/v1/clusters?region={other}")).await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn tree_position_update_recalculates_cluster_center() {
    let app = spawn_app().await;

    // Create cluster with one tree at (53.50, 9.90)
    let tree_id = insert_tree_at(&app, 53.50, 9.90, "T-POS").await;

    let cluster_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Position Test",
                "address": "X",
                "description": "X",
                "soil_condition": "Su3",
                "tree_ids": [tree_id]
            }),
        )
        .await;
    let cluster: serde_json::Value = cluster_resp.json().await.unwrap();
    let cluster_id = cluster["id"].as_str().unwrap();

    // Verify initial center at (53.50, 9.90)
    let before = app.get(&format!("/api/v1/clusters/{}", cluster_id)).await;
    let before_body: serde_json::Value = before.json().await.unwrap();
    assert!((before_body["latitude"].as_f64().unwrap() - 53.50).abs() < 0.001);
    assert!((before_body["longitude"].as_f64().unwrap() - 9.90).abs() < 0.001);

    // Move tree to (53.60, 10.10) → TreeCoordinateChanged event → cluster recalc
    let update_body = serde_json::json!({
        "species": "Eiche",
        "number": "T-POS",
        "planting_year": 2020,
        "latitude": 53.60,
        "longitude": 10.10,
        "description": "Test",
        "tree_cluster_id": cluster_id
    });
    let update_resp = app
        .put_json(&format!("/api/v1/trees/{}", tree_id), &update_body)
        .await;
    assert_eq!(update_resp.status().as_u16(), 200);

    // Cluster center should now be at (53.60, 10.10)
    let after = app.get(&format!("/api/v1/clusters/{}", cluster_id)).await;
    let after_body: serde_json::Value = after.json().await.unwrap();
    let after_lat = after_body["latitude"].as_f64().unwrap();
    let after_lng = after_body["longitude"].as_f64().unwrap();
    assert!(
        (after_lat - 53.60).abs() < 0.001,
        "Cluster lat should be ~53.60, got {after_lat}"
    );
    assert!(
        (after_lng - 10.10).abs() < 0.001,
        "Cluster lng should be ~10.10, got {after_lng}"
    );
}

// -- Cluster boundary (convex hull) --

#[tokio::test]
async fn list_cluster_boundaries_returns_empty_when_none_exist() {
    let app = spawn_app().await;
    let resp = app.get("/api/v1/clusters/boundaries").await;
    assert_eq!(resp.status().as_u16(), 200);
    let json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(json["data"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn list_cluster_boundaries_returns_polygon_for_cluster_with_trees() {
    let app = spawn_app().await;

    // Three trees forming a triangle → a real convex hull.
    let t1 = insert_tree_at(&app, 53.550, 9.990, "T-BND-1").await;
    let t2 = insert_tree_at(&app, 53.560, 9.990, "T-BND-2").await;
    let t3 = insert_tree_at(&app, 53.555, 10.000, "T-BND-3").await;

    let body = serde_json::json!({
        "name": "Boundary Cluster",
        "address": "Hüllenweg 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [t1, t2, t3],
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(resp.status().as_u16(), 201);

    let resp = app.get("/api/v1/clusters/boundaries").await;
    assert_eq!(resp.status().as_u16(), 200);
    let json: serde_json::Value = resp.json().await.unwrap();
    let data = json["data"].as_array().unwrap();
    assert_eq!(data.len(), 1, "one non-archived cluster with trees");

    assert_eq!(data[0]["name"], "Boundary Cluster");
    assert_eq!(data[0]["watering_status"], "unknown");
    // GeoJSON geometry: a buffered hull is always a Polygon.
    assert_eq!(data[0]["boundary"]["type"], "Polygon");
    let rings = data[0]["boundary"]["coordinates"].as_array().unwrap();
    assert!(
        !rings.is_empty(),
        "polygon must have at least an exterior ring"
    );
    assert!(
        rings[0].as_array().unwrap().len() >= 4,
        "a polygon ring is closed and has >= 4 positions"
    );
}

#[tokio::test]
async fn list_cluster_boundaries_handles_single_tree_as_buffered_circle() {
    let app = spawn_app().await;

    let t1 = insert_tree_at(&app, 53.55, 9.99, "T-BND-SINGLE").await;
    let body = serde_json::json!({
        "name": "Single Tree Cluster",
        "address": "Einzelweg 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [t1],
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(resp.status().as_u16(), 201);

    let resp = app.get("/api/v1/clusters/boundaries").await;
    let json: serde_json::Value = resp.json().await.unwrap();
    let data = json["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    // Buffering a single point yields a Polygon (circle), not a Point.
    assert_eq!(data[0]["boundary"]["type"], "Polygon");
}

#[tokio::test]
async fn list_cluster_boundaries_excludes_archived_clusters() {
    let app = spawn_app().await;

    let t1 = insert_tree_at(&app, 53.550, 9.990, "T-BND-ARCH-1").await;
    let t2 = insert_tree_at(&app, 53.560, 9.990, "T-BND-ARCH-2").await;
    let t3 = insert_tree_at(&app, 53.555, 10.000, "T-BND-ARCH-3").await;

    let body = serde_json::json!({
        "name": "Archived Cluster",
        "address": "Archivweg 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [t1, t2, t3],
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    let cluster: serde_json::Value = resp.json().await.unwrap();
    let id = uuid::Uuid::parse_str(cluster["id"].as_str().unwrap()).unwrap();

    sqlx::query("UPDATE tree_clusters SET archived = true WHERE id = $1")
        .bind(id)
        .execute(&app.db_pool)
        .await
        .unwrap();

    let resp = app.get("/api/v1/clusters/boundaries").await;
    let json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(
        json["data"].as_array().unwrap().len(),
        0,
        "archived clusters must be excluded from boundaries"
    );
}

async fn boundary_max_latitude(app: &testkit::TestApp) -> Option<f64> {
    let resp = app.get("/api/v1/clusters/boundaries").await;
    assert_eq!(resp.status().as_u16(), 200);
    let json: serde_json::Value = resp.json().await.unwrap();
    let cluster = json["data"].as_array().unwrap().first()?.clone();
    cluster["boundary"]["coordinates"][0]
        .as_array()
        .unwrap()
        .iter()
        .map(|position| position[1].as_f64().unwrap())
        .reduce(f64::max)
}

#[tokio::test]
async fn cluster_boundary_follows_tree_moves_and_removals() {
    let app = spawn_app().await;

    let t1 = insert_tree_at(&app, 53.550, 9.990, "T-BND-MOVE-1").await;
    let t2 = insert_tree_at(&app, 53.560, 9.990, "T-BND-MOVE-2").await;
    let t3 = insert_tree_at(&app, 53.555, 10.000, "T-BND-MOVE-3").await;
    let cluster = serde_json::json!({
        "name": "Wandernde Gruppe",
        "address": "Hüllenweg 2",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [t1, t2, t3],
    });
    let resp = app.post_json("/api/v1/clusters", &cluster).await;
    assert_eq!(resp.status().as_u16(), 201);
    let cluster_id = resp.json::<serde_json::Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();

    let before = boundary_max_latitude(&app).await.unwrap();
    assert!(before < 53.570, "outline starts around the triangle");

    let moved = serde_json::json!({
        "species": "Eiche",
        "number": "T-BND-MOVE-3",
        "planting_year": 2020,
        "latitude": 53.600,
        "longitude": 10.000,
        "description": "Test",
        "tree_cluster_id": cluster_id,
    });
    let resp = app.put_json(&format!("/api/v1/trees/{t3}"), &moved).await;
    assert_eq!(resp.status().as_u16(), 200);
    let after_move = boundary_max_latitude(&app).await.unwrap();
    assert!(
        after_move > 53.600,
        "outline must grow to the moved tree, reached {after_move}"
    );

    let emptied = serde_json::json!({
        "name": "Wandernde Gruppe",
        "address": "Hüllenweg 2",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [],
    });
    let resp = app
        .put_json(&format!("/api/v1/clusters/{cluster_id}"), &emptied)
        .await;
    assert_eq!(resp.status().as_u16(), 200);
    assert_eq!(
        boundary_max_latitude(&app).await,
        None,
        "a cluster without trees has no outline"
    );
}

// -- GET /clusters/statistics --

#[tokio::test]
async fn cluster_statistics_returns_correct_counts() {
    let app = spawn_app().await;

    // Two trees for cluster A (bad), one tree for cluster B (bad), two trees for cluster C (good)
    let t1 = insert_tree_at(&app, 53.55, 9.99, "T-STAT-1").await;
    let t2 = insert_tree_at(&app, 53.56, 9.98, "T-STAT-2").await;
    let t3 = insert_tree_at(&app, 53.57, 9.97, "T-STAT-3").await;
    let t4 = insert_tree_at(&app, 53.58, 9.96, "T-STAT-4").await;
    let t5 = insert_tree_at(&app, 53.59, 9.95, "T-STAT-5").await;

    let cluster_a_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Stats Cluster A",
                "address": "Stat Allee 1",
                "description": "bad cluster 1",
                "soil_condition": "Su3",
                "tree_ids": [t1, t2],
            }),
        )
        .await;
    assert_eq!(cluster_a_resp.status().as_u16(), 201);
    let cluster_a: serde_json::Value = cluster_a_resp.json().await.unwrap();
    let cluster_a_id = uuid::Uuid::parse_str(cluster_a["id"].as_str().unwrap()).unwrap();

    let cluster_b_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Stats Cluster B",
                "address": "Stat Allee 2",
                "description": "bad cluster 2",
                "soil_condition": "Su3",
                "tree_ids": [t3],
            }),
        )
        .await;
    assert_eq!(cluster_b_resp.status().as_u16(), 201);
    let cluster_b: serde_json::Value = cluster_b_resp.json().await.unwrap();
    let cluster_b_id = uuid::Uuid::parse_str(cluster_b["id"].as_str().unwrap()).unwrap();

    let cluster_c_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Stats Cluster C",
                "address": "Stat Allee 3",
                "description": "good cluster",
                "soil_condition": "Su3",
                "tree_ids": [t4, t5],
            }),
        )
        .await;
    assert_eq!(cluster_c_resp.status().as_u16(), 201);
    let cluster_c: serde_json::Value = cluster_c_resp.json().await.unwrap();
    let cluster_c_id = uuid::Uuid::parse_str(cluster_c["id"].as_str().unwrap()).unwrap();

    // Force watering_status directly — no sensor data needed
    sqlx::query("UPDATE tree_clusters SET watering_status = 'bad' WHERE id = $1")
        .bind(cluster_a_id)
        .execute(&app.db_pool)
        .await
        .unwrap();
    sqlx::query("UPDATE tree_clusters SET watering_status = 'bad' WHERE id = $1")
        .bind(cluster_b_id)
        .execute(&app.db_pool)
        .await
        .unwrap();
    sqlx::query("UPDATE tree_clusters SET watering_status = 'good' WHERE id = $1")
        .bind(cluster_c_id)
        .execute(&app.db_pool)
        .await
        .unwrap();

    let resp = app.get("/api/v1/clusters/statistics").await;
    assert_eq!(resp.status().as_u16(), 200);

    let stats: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(
        stats["total"].as_i64().unwrap(),
        3,
        "three non-archived clusters"
    );
    assert_eq!(stats["bad"].as_i64().unwrap(), 2, "two clusters set to bad");
    assert_eq!(
        stats["good"].as_i64().unwrap(),
        1,
        "one cluster set to good"
    );
    assert_eq!(
        stats["trees"].as_i64().unwrap(),
        5,
        "five trees across all clusters"
    );
    assert_eq!(stats["moderate"].as_i64().unwrap(), 0);
    assert_eq!(stats["justWatered"].as_i64().unwrap(), 0);
    assert_eq!(stats["unknown"].as_i64().unwrap(), 0);
}

// -- list_clusters: query search, sort=moisture, sensorCount --

#[tokio::test]
async fn list_clusters_search_sort_and_sensor_count() {
    let app = spawn_app().await;

    // Sensor for one of the Hafenspitze trees
    insert_sensor(&app, "s-hafen-1").await;

    // Hafenspitze: 3 trees, 1 with a sensor
    let t_hafen_1 = insert_tree_with(&app, "T-HAFEN-1", Some("s-hafen-1"), "unknown").await;
    let t_hafen_2 = insert_tree_with(&app, "T-HAFEN-2", None, "unknown").await;
    let t_hafen_3 = insert_tree_with(&app, "T-HAFEN-3", None, "unknown").await;

    // Zob-Vorplatz: 1 tree, no sensor
    let t_zob = insert_tree_with(&app, "T-ZOB-1", None, "unknown").await;

    let hafen_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Hafenspitze",
                "address": "Hafen 1",
                "description": "Test",
                "soil_condition": "Su3",
                "tree_ids": [t_hafen_1, t_hafen_2, t_hafen_3],
            }),
        )
        .await;
    assert_eq!(hafen_resp.status().as_u16(), 201);
    let hafen: serde_json::Value = hafen_resp.json().await.unwrap();
    let hafen_id = uuid::Uuid::parse_str(hafen["id"].as_str().unwrap()).unwrap();

    let zob_resp = app
        .post_json(
            "/api/v1/clusters",
            &serde_json::json!({
                "name": "Zob-Vorplatz",
                "address": "Zob 1",
                "description": "Test",
                "soil_condition": "Su3",
                "tree_ids": [t_zob],
            }),
        )
        .await;
    assert_eq!(zob_resp.status().as_u16(), 201);
    let zob: serde_json::Value = zob_resp.json().await.unwrap();
    let zob_id = uuid::Uuid::parse_str(zob["id"].as_str().unwrap()).unwrap();

    // Give Hafenspitze lower moisture so it sorts before Zob-Vorplatz on asc
    sqlx::query("UPDATE tree_clusters SET moisture_level = $1 WHERE id = $2")
        .bind(0.2_f64)
        .bind(hafen_id)
        .execute(&app.db_pool)
        .await
        .unwrap();
    sqlx::query("UPDATE tree_clusters SET moisture_level = $1 WHERE id = $2")
        .bind(0.8_f64)
        .bind(zob_id)
        .execute(&app.db_pool)
        .await
        .unwrap();

    // 1. query=Hafen → only Hafenspitze, sensorCount == 1
    let resp = app.get("/api/v1/clusters?query=Hafen").await;
    assert_eq!(resp.status().as_u16(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert_eq!(
        data.len(),
        1,
        "query=Hafen should return exactly one cluster"
    );
    assert_eq!(data[0]["name"], "Hafenspitze");
    assert_eq!(
        data[0]["sensorCount"].as_i64().unwrap(),
        1,
        "Hafenspitze has 1 sensor-equipped tree"
    );

    // 2. sort=moisture&order=asc → Hafenspitze (0.2) before Zob-Vorplatz (0.8)
    let resp = app.get("/api/v1/clusters?sort=moisture&order=asc").await;
    assert_eq!(resp.status().as_u16(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    let data = body["data"].as_array().unwrap();
    assert!(data.len() >= 2, "at least two clusters must be present");
    let names: Vec<&str> = data.iter().filter_map(|c| c["name"].as_str()).collect();
    let hafen_pos = names.iter().position(|&n| n == "Hafenspitze").unwrap();
    let zob_pos = names.iter().position(|&n| n == "Zob-Vorplatz").unwrap();
    assert!(
        hafen_pos < zob_pos,
        "Hafenspitze (moisture 0.2) must come before Zob-Vorplatz (moisture 0.8) when sorted asc"
    );

    // 3. sort=trees → ordered by tree count in both directions
    for (order, hafen_first) in [("desc", true), ("asc", false)] {
        let resp = app
            .get(&format!("/api/v1/clusters?sort=trees&order={order}"))
            .await;
        assert_eq!(resp.status().as_u16(), 200);
        let body: serde_json::Value = resp.json().await.unwrap();
        let names: Vec<&str> = body["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        let hafen_pos = names.iter().position(|&n| n == "Hafenspitze").unwrap();
        let zob_pos = names.iter().position(|&n| n == "Zob-Vorplatz").unwrap();
        assert_eq!(
            hafen_pos < zob_pos,
            hafen_first,
            "sort=trees&order={order}: Hafenspitze has 3 trees, Zob-Vorplatz 1"
        );
    }

    // 4. sort=watering_status → the drier cluster first on asc
    for (id, status) in [(hafen_id, "good"), (zob_id, "bad")] {
        sqlx::query("UPDATE tree_clusters SET watering_status = $1::watering_status WHERE id = $2")
            .bind(status)
            .bind(id)
            .execute(&app.db_pool)
            .await
            .unwrap();
    }
    for (order, zob_first) in [("asc", true), ("desc", false)] {
        let resp = app
            .get(&format!(
                "/api/v1/clusters?sort=watering_status&order={order}"
            ))
            .await;
        assert_eq!(resp.status().as_u16(), 200);
        let body: serde_json::Value = resp.json().await.unwrap();
        let names: Vec<&str> = body["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        let hafen_pos = names.iter().position(|&n| n == "Hafenspitze").unwrap();
        let zob_pos = names.iter().position(|&n| n == "Zob-Vorplatz").unwrap();
        assert_eq!(
            zob_pos < hafen_pos,
            zob_first,
            "sort=watering_status&order={order}: Zob-Vorplatz is bad, Hafenspitze good"
        );
    }
}

#[tokio::test]
async fn list_clusters_query_escapes_like_wildcards() {
    let app = spawn_app().await;
    create_cluster_named(&app, "Wildcard Alpha").await;
    create_cluster_named(&app, "Wildcard Beta").await;

    // %25 = a literal '%' — it must match nothing, not everything.
    let response = app.get("/api/v1/clusters?query=%25").await;
    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(
        body["data"].as_array().unwrap().len(),
        0,
        "a literal % in the search query must not act as a wildcard"
    );
}

#[tokio::test]
async fn list_clusters_query_rejects_overlong_input() {
    let app = spawn_app().await;
    let q = "a".repeat(101);
    let response = app.get(&format!("/api/v1/clusters?query={q}")).await;
    assert_eq!(response.status().as_u16(), 400);
}

const ROOT_ORG_ID: &str = "01980000-0000-7000-8000-000000000001";

async fn insert_sibling_org(app: &testkit::TestApp, name: &str) -> Id<Organization> {
    let id = uuid::Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, $3)",
        id,
        uuid::Uuid::parse_str(ROOT_ORG_ID).unwrap(),
        name,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    Id::new(id)
}

async fn create_just_watered_cluster(
    app: &testkit::TestApp,
    org: Id<Organization>,
    last_watered: chrono::DateTime<Utc>,
) -> Id<irrigation_domain::cluster::TreeCluster> {
    let body = serde_json::json!({
        "name": "Just Watered",
        "address": "Gartenweg 1",
        "description": "Test",
        "soil_condition": "Su3",
        "tree_ids": [],
        "organization_id": org.value().to_string(),
    });
    let resp = app.post_json("/api/v1/clusters", &body).await;
    assert_eq!(resp.status().as_u16(), 201);
    let cluster: serde_json::Value = resp.json().await.unwrap();
    let id = uuid::Uuid::parse_str(cluster["id"].as_str().unwrap()).unwrap();

    sqlx::query!(
        r#"UPDATE tree_clusters
           SET watering_status = 'just_watered', last_watered = $2
           WHERE id = $1"#,
        id,
        last_watered.naive_utc(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    Id::new(id)
}

#[tokio::test]
async fn just_watered_before_is_scoped_to_one_organization() {
    let app = spawn_app().await;
    let org_a = Id::<Organization>::new(uuid::Uuid::parse_str(ROOT_ORG_ID).unwrap());
    let org_b = insert_sibling_org(&app, "Nachbarorganisation").await;

    let a = create_just_watered_cluster(&app, org_a, Utc::now() - Duration::days(3)).await;
    let b = create_just_watered_cluster(&app, org_b, Utc::now() - Duration::days(3)).await;

    let repo = PgTreeClusterRepository::new(app.db_pool.clone());
    let found = repo.just_watered_before(org_a, Utc::now()).await.unwrap();

    assert_eq!(found.iter().map(|c| c.id).collect::<Vec<_>>(), vec![a]);
    assert!(!found.iter().any(|c| c.id == b));
}

/// The sweep reads a TTL per organization, so two organizations that watered
/// at the same moment must fall due at different times.
#[tokio::test]
async fn the_sweep_expires_each_organization_on_its_own_ttl() {
    use irrigation_domain::settings::{JustWateredTtl, WaterDemand};
    use irrigation_server::settings::{IrrigationDefaults, repository::PgIrrigationSettings};
    use std::sync::Arc;

    let app = spawn_app().await;
    let short = Id::<Organization>::new(uuid::Uuid::parse_str(ROOT_ORG_ID).unwrap());
    let long = insert_sibling_org(&app, "Lange Nachwirkzeit").await;

    crate::settings_repo::set_just_watered_ttl(&app, short.value(), 3_600).await;
    crate::settings_repo::set_just_watered_ttl(&app, long.value(), 1_209_600).await;

    let watered_at = Utc::now() - Duration::hours(2);
    let due = create_just_watered_cluster(&app, short, watered_at).await;
    let not_due = create_just_watered_cluster(&app, long, watered_at).await;

    // Both organizations carry their own TTL, so the defaults are never consulted.
    let defaults = IrrigationDefaults {
        water_demand: WaterDemand::new(100.0).unwrap(),
        just_watered_ttl: JustWateredTtl::new(86_400).unwrap(),
    };
    let org_reader = Arc::new(
        server::infra::pg_organization::PgOrganizationRepository::new(app.db_pool.clone()),
    );
    let settings = PgIrrigationSettings::new(app.db_pool.clone(), defaults, org_reader.clone());

    let clusters = crate::helpers::irrigation_cluster_service(&app);
    let released = irrigation_server::infra::watering_status_expiry::sweep_once(
        &clusters,
        org_reader.as_ref(),
        &settings,
        Utc::now(),
    )
    .await;

    assert_eq!(released, 1, "only the one-hour organization may fall due");

    let repo = PgTreeClusterRepository::new(app.db_pool.clone());
    assert_eq!(
        repo.by_id(due).await.unwrap().watering_status(),
        irrigation_domain::watering_status::WateringStatus::Unknown,
    );
    assert_eq!(
        repo.by_id(not_due).await.unwrap().watering_status(),
        irrigation_domain::watering_status::WateringStatus::JustWatered,
    );
}

async fn set_cluster_last_watered(app: &testkit::TestApp, id: &str, last_watered: &str) {
    let last_watered = chrono::DateTime::parse_from_rfc3339(last_watered)
        .unwrap()
        .with_timezone(&Utc);
    sqlx::query("UPDATE tree_clusters SET last_watered = $2 WHERE id = $1")
        .bind(uuid::Uuid::parse_str(id).unwrap())
        .bind(last_watered.naive_utc())
        .execute(&app.db_pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn list_clusters_sorts_by_last_watered_descending() {
    let app = spawn_app().await;
    let dry = create_cluster_named(&app, "Alte Allee").await;
    let fresh = create_cluster_named(&app, "Bahnhofsplatz").await;
    set_cluster_last_watered(&app, &fresh, "2026-09-01T08:00:00Z").await;
    set_cluster_last_watered(&app, &dry, "2026-08-01T08:00:00Z").await;

    let response = app
        .get("/api/v1/clusters?sort=last_watered&order=desc")
        .await;
    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();

    let names: Vec<&str> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    // The fixtures disagree with the default name order on purpose.
    assert_eq!(names, vec!["Bahnhofsplatz", "Alte Allee"]);
}

#[tokio::test]
async fn list_clusters_reports_the_prefilter_total() {
    let app = spawn_app().await;
    create_cluster_named(&app, "Alte Allee").await;
    create_cluster_named(&app, "Bahnhofsplatz").await;

    let response = app.get("/api/v1/clusters?query=bahnhof").await;
    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(body["pagination"]["total_records"], 1);
    assert_eq!(body["pagination"]["total_unfiltered"], 2);
}

#[tokio::test]
async fn list_clusters_filters_by_repeated_id() {
    let app = spawn_app().await;
    let a = create_cluster(&app).await;
    let b = create_cluster(&app).await;
    create_cluster(&app).await;

    let response = app.get(&format!("/api/v1/clusters?id={a}&id={b}")).await;
    assert_eq!(response.status().as_u16(), 200);
    let body: serde_json::Value = response.json().await.unwrap();

    let mut ids: Vec<String> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort_unstable();
    let mut expected = vec![a.to_string(), b.to_string()];
    expected.sort_unstable();
    assert_eq!(ids, expected);
}

async fn irrigation_plan(
    app: &testkit::TestApp,
    vehicle: uuid::Uuid,
    stops: &[uuid::Uuid],
) -> String {
    let res = app
        .post_json(
            "/api/v1/plans",
            &serde_json::json!({
                "module": "irrigation",
                "date": "2026-05-01T08:00:00Z",
                "description": "Bewaesserung",
                "transporter_id": vehicle,
                "stops": stops,
                "user_ids": []
            }),
        )
        .await;
    assert_eq!(res.status().as_u16(), 201);
    let plan: serde_json::Value = res.json().await.unwrap();
    plan["id"].as_str().unwrap().to_string()
}

async fn set_plan_status(
    app: &testkit::TestApp,
    plan_id: &str,
    vehicle: uuid::Uuid,
    stops: &[uuid::Uuid],
    status: &str,
    outcomes: serde_json::Value,
) {
    let res = app
        .put_json(
            &format!("/api/v1/plans/{plan_id}"),
            &serde_json::json!({
                "date": "2026-05-01T08:00:00Z",
                "description": "Bewaesserung",
                "status": status,
                "transporter_id": vehicle,
                "stops": stops,
                "user_ids": [],
                "cancellation_note": "",
                "outcomes": outcomes
            }),
        )
        .await;
    assert_eq!(res.status().as_u16(), 200);
}

#[tokio::test]
async fn a_deleted_cluster_disappears_from_planned_and_finished_plans() {
    let app = spawn_app().await;
    let vehicle =
        crate::vehicle::create_vehicle_with(&app, serde_json::json!({ "water": 5000.0 })).await;
    let (gone, kept) = (create_cluster(&app).await, create_cluster(&app).await);
    let stops = [gone, kept];

    let planned = irrigation_plan(&app, vehicle, &stops).await;
    let finished = irrigation_plan(&app, vehicle, &stops).await;
    set_plan_status(
        &app,
        &finished,
        vehicle,
        &stops,
        "active",
        serde_json::Value::Null,
    )
    .await;
    set_plan_status(
        &app,
        &finished,
        vehicle,
        &stops,
        "finished",
        serde_json::json!([
            { "stop": gone, "completed": true, "amount": 300.0 },
            { "stop": kept, "completed": true, "amount": 200.0 }
        ]),
    )
    .await;

    let response = app.delete(&format!("/api/v1/clusters/{gone}")).await;
    assert_eq!(response.status().as_u16(), 204);

    for plan_id in [&planned, &finished] {
        let plan: serde_json::Value = app
            .get(&format!("/api/v1/plans/{plan_id}"))
            .await
            .json()
            .await
            .unwrap();
        assert_eq!(plan["stops"], serde_json::json!([kept]));
        let outcomes = plan["outcomes"].as_array().unwrap();
        assert_eq!(outcomes.len(), 1);
        assert_eq!(outcomes[0]["stop"], serde_json::json!(kept));
    }
}
