use crate::helpers::{IrrigationFixtures, spawn_app, tree_target};
use serde_json::json;
use testkit::TestApp;
use uuid::Uuid;

async fn insert_sensor(app: &testkit::TestApp, id: &str) {
    let model_id = app.ecodrizzler_model_id().await;
    insert_sensor_with_model(app, id, model_id).await;
}

async fn insert_sensor_with_model(app: &testkit::TestApp, id: &str, model_id: uuid::Uuid) {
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

// Raw sqlx::query so this fixture doesn't need an offline-cache entry.
async fn insert_tree(app: &TestApp, number: &str, cluster_id: Option<uuid::Uuid>) -> uuid::Uuid {
    let tree_id = uuid::Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO trees (id, tree_cluster_id, planting_year, species, number, latitude,
                              longitude, geometry, description, watering_status, organization_id)
        VALUES ($1, $2, $3, 'Eiche', $4, 53.55, 9.99,
                ST_SetSRID(ST_MakePoint(9.99, 53.55), 4326), 'Test', 'unknown',
                '01980000-0000-7000-8000-000000000001')"#,
    )
    .bind(tree_id)
    .bind(cluster_id)
    .bind(current_year())
    .bind(number)
    .execute(&app.db_pool)
    .await
    .unwrap();
    tree_id
}

fn current_year() -> i32 {
    chrono::Datelike::year(&chrono::Utc::now())
}

async fn link_sensor_to_new_tree(app: &TestApp, sensor_id: &str) {
    let tree_id = insert_tree(app, &format!("T-{sensor_id}"), None).await;
    app.attach_sensor_to_tree(sensor_id, tree_id).await;
}

// Raw sqlx::query so this fixture doesn't need an offline-cache entry.
async fn link_sensor_to_new_tree_in_cluster(
    app: &testkit::TestApp,
    sensor_id: &str,
    cluster_name: &str,
) -> uuid::Uuid {
    let cluster_id = uuid::Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO tree_clusters (id, name, address, description, moisture_level,
                                      organization_id)
        VALUES ($1, $2, 'Teststraße 1', 'Test', 0.5,
                '01980000-0000-7000-8000-000000000001')"#,
    )
    .bind(cluster_id)
    .bind(cluster_name)
    .execute(&app.db_pool)
    .await
    .unwrap();

    let tree_id = insert_tree(app, &format!("T-{sensor_id}"), Some(cluster_id)).await;
    app.attach_sensor_to_tree(sensor_id, tree_id).await;
    cluster_id
}

async fn list_ids(app: &testkit::TestApp, query: &str) -> Vec<String> {
    let body: serde_json::Value = app
        .get(&format!("/api/v1/sensors?{query}"))
        .await
        .json()
        .await
        .unwrap();
    body["data"]
        .as_array()
        .expect("list response carries a data array")
        .iter()
        .map(|s| s["id"].as_str().unwrap().to_owned())
        .collect()
}

async fn insert_reading(app: &testkit::TestApp, sensor_id: &str, data: serde_json::Value) {
    sqlx::query!(
        r#"INSERT INTO sensor_data (id, sensor_id, data) VALUES ($1, $2, $3)"#,
        uuid::Uuid::now_v7(),
        sensor_id,
        data,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn get_tree_by_sensor_returns_linked_tree() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-tree").await;
    let tree_id = insert_tree(&app, "T-LINK", None).await;
    app.attach_sensor_to_tree("sensor-tree", tree_id).await;

    let response = app.get("/api/v1/sensors/sensor-tree/tree").await;
    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["number"], "T-LINK");
    assert_eq!(body["sensor"]["id"], "sensor-tree");
}

#[tokio::test]
async fn get_tree_by_sensor_returns_404_for_unknown_sensor() {
    let app = spawn_app().await;

    let response = app.get("/api/v1/sensors/does-not-exist/tree").await;

    assert_eq!(response.status().as_u16(), 404);
}

#[tokio::test]
async fn get_tree_by_sensor_returns_404_when_no_tree_linked() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-orphan").await;

    let response = app.get("/api/v1/sensors/sensor-orphan/tree").await;

    assert_eq!(response.status().as_u16(), 404);
}

#[tokio::test]
async fn ingest_via_create_and_activate_updates_watering_status() {
    let app = spawn_app().await;

    // 1. Register a prepared sensor through the public API.
    let model_id = app.ecodrizzler_model_id().await;
    let create_body = serde_json::json!({
        "id": "sensor-mq-1",
        "sensor_type": "lorawan",
        "model_id": model_id,
        "lorawan": {
            "serial_number": "SN", "dev_eui": "a81758fffe0c3b52",
            "app_eui": "70b3d57ed00abcd1", "app_key": "00112233445566778899aabbccddeeff"
        }
    });
    let r = app.post_json("/api/v1/sensors", &create_body).await;
    assert_eq!(r.status().as_u16(), 201);

    // 2. Insert a tree (planted this year so year=0 calibration applies)
    //    and activate the sensor against it.
    let planting_year: i32 = chrono::Utc::now()
        .date_naive()
        .format("%Y")
        .to_string()
        .parse()
        .unwrap();
    let tree_id = uuid::Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, description, organization_id)
        VALUES ($1, $2, 'Eiche', 'T-MQ-1', 53.55, 9.99,
                ST_SetSRID(ST_MakePoint(9.99, 53.55), 4326), 'Test', '01980000-0000-7000-8000-000000000001')"#,
        tree_id,
        planting_year,
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    let act = app
        .post_json(
            "/api/v1/sensors/sensor-mq-1/activate",
            &tree_target(tree_id),
        )
        .await;
    assert_eq!(act.status().as_u16(), 200);

    // 3. 50 centibar with 0/1-year defaults (lower=25, higher=33) → score=2 → Bad.
    app.ingest_ecodrizzler("sensor-mq-1", 50)
        .await
        .expect("ingest should succeed");

    let tree_status: String = sqlx::query_scalar!(
        r#"SELECT watering_status::text AS "ws!" FROM trees WHERE number = 'T-MQ-1'"#,
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(tree_status, "bad");

    assert_eq!(
        app.sensor_of_tree(tree_id).await.as_deref(),
        Some("sensor-mq-1")
    );
}

#[tokio::test]
async fn list_trees_embeds_sensor_latest_reading() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-tree-data").await;
    let tree_id = insert_tree(&app, "T-DATA", None).await;
    app.attach_sensor_to_tree("sensor-tree-data", tree_id).await;
    insert_reading(
        &app,
        "sensor-tree-data",
        serde_json::json!({"temperature": 19.1}),
    )
    .await;

    // The tree list endpoint batch-resolves embedded sensors via view_by_ids.
    let response = app.get("/api/v1/trees").await;
    assert_eq!(response.status().as_u16(), 200);

    let body: serde_json::Value = response.json().await.unwrap();
    let tree = &body["data"][0];
    let latest = &tree["sensor"]["latest_data"];
    assert!(
        !latest.is_null(),
        "latest_data should be embedded via view_by_ids, got: {}",
        tree["sensor"]
    );
    assert_eq!(latest["data"]["temperature"], 19.1);
}

#[tokio::test]
async fn ingest_for_known_sensor_updates_tree_watering_status() {
    let app = spawn_app().await;

    insert_sensor(&app, "sensor-known").await;
    let tree_id = insert_tree(&app, "T-KN", None).await;
    app.attach_sensor_to_tree("sensor-known", tree_id).await;

    // 5 centibar < 25 lower → score=0 → Good.
    app.ingest_ecodrizzler("sensor-known", 5).await.unwrap();

    let tree_status: String = sqlx::query_scalar!(
        r#"SELECT watering_status::text AS "ws!" FROM trees WHERE number = 'T-KN'"#,
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(tree_status, "good");
}

async fn cluster_sensor_ids(app: &TestApp, cluster_id: uuid::Uuid) -> Vec<String> {
    let res = app
        .get(&format!("/api/v1/clusters/{cluster_id}/sensor-ids"))
        .await;
    assert_eq!(res.status().as_u16(), 200);
    res.json().await.unwrap()
}

#[tokio::test]
async fn sensor_list_filters_by_cluster_through_its_sensor_ids() {
    let app = spawn_app().await;
    insert_sensor(&app, "eui-000000000000000a").await;
    insert_sensor(&app, "eui-000000000000000b").await;
    insert_sensor(&app, "eui-000000000000000c").await;
    let north = link_sensor_to_new_tree_in_cluster(&app, "eui-000000000000000a", "Nord").await;
    let south = link_sensor_to_new_tree_in_cluster(&app, "eui-000000000000000b", "Süd").await;
    // Linked to a tree, but that tree sits in no cluster.
    link_sensor_to_new_tree(&app, "eui-000000000000000c").await;

    let north_ids = cluster_sensor_ids(&app, north).await;
    assert_eq!(north_ids, vec!["eui-000000000000000a".to_owned()]);
    let mut both = north_ids;
    both.extend(cluster_sensor_ids(&app, south).await);

    let query: Vec<String> = both.iter().map(|id| format!("id={id}")).collect();
    assert_eq!(
        list_ids(&app, &query.join("&")).await,
        vec![
            "eui-000000000000000a".to_owned(),
            "eui-000000000000000b".to_owned()
        ]
    );
}

#[tokio::test]
async fn sensor_list_labels_and_locates_the_target() {
    let app = spawn_app().await;
    insert_sensor(&app, "eui-000000000000000a").await;
    insert_sensor(&app, "eui-000000000000000b").await;
    link_sensor_to_new_tree_in_cluster(&app, "eui-000000000000000a", "Nord").await;
    link_sensor_to_new_tree(&app, "eui-000000000000000b").await;

    let body: serde_json::Value = app.get("/api/v1/sensors").await.json().await.unwrap();
    let sensors = body["data"].as_array().unwrap();

    let in_cluster = &sensors[0];
    assert_eq!(in_cluster["id"], "eui-000000000000000a");
    assert_eq!(in_cluster["target"]["module"], "irrigation");
    assert_eq!(in_cluster["target"]["kind"], "tree");
    assert_eq!(in_cluster["target_label"], "Nord");
    assert_eq!(in_cluster["location"]["latitude"], 53.55);

    // A tree without a cluster has no label.
    let clusterless = &sensors[1];
    assert_eq!(clusterless["id"], "eui-000000000000000b");
    assert!(clusterless["target_label"].is_null());
}

fn valid_create_body(id: &str, model_id: Uuid) -> serde_json::Value {
    json!({
        "id": id,
        "sensor_type": "lorawan",
        "model_id": model_id,
        "lorawan": {
            "serial_number": "SN-001",
            "dev_eui": "a81758fffe0c3b52",
            "app_eui": "70b3d57ed00abcd1",
            "app_key": "00112233445566778899aabbccddeeff"
        }
    })
}

#[tokio::test]
async fn create_sensor_for_ges_1000_returns_201() {
    let app = spawn_app().await;
    let model_id = app.ges_1000_model_id().await;
    let resp = app
        .post_json("/api/v1/sensors", &valid_create_body("eui-ges-1", model_id))
        .await;
    assert_eq!(resp.status().as_u16(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["model"]["id"], model_id.to_string());
    assert_eq!(body["model"]["name"], "GES-1000");
    assert_eq!(body["status"], "prepared");
}

#[tokio::test]
async fn get_sensor_model_returns_abilities_for_eco_drizzler() {
    let app = spawn_app().await;
    let model_id = app.ecodrizzler_model_id().await;
    let r = app
        .get(&format!("/api/v1/sensors/models/{}", model_id))
        .await;
    assert_eq!(r.status().as_u16(), 200);
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["name"], "EcoDrizzler");
    let abilities = body["abilities"].as_array().unwrap();
    // 3x soil_tension (30/60/90) + 1x soil_moisture@15 + temperature@15 + humidity@15
    assert_eq!(abilities.len(), 6, "abilities = {abilities:#?}");

    let st_count = abilities
        .iter()
        .filter(|a| a["ability"] == "soil_tension")
        .count();
    assert_eq!(st_count, 3, "abilities = {abilities:#?}");
}

#[tokio::test]
async fn get_sensor_model_returns_abilities_for_ges_1000() {
    let app = spawn_app().await;
    let model_id = app.ges_1000_model_id().await;
    let r = app
        .get(&format!("/api/v1/sensors/models/{}", model_id))
        .await;
    assert_eq!(r.status().as_u16(), 200);
    let body: serde_json::Value = r.json().await.unwrap();
    assert_eq!(body["name"], "GES-1000");
    let abilities = body["abilities"].as_array().unwrap();
    assert_eq!(abilities.len(), 5, "abilities = {abilities:#?}");
    let depths_for = |name: &str| {
        let mut ds: Vec<i64> = abilities
            .iter()
            .filter(|a| a["ability"] == name)
            .filter_map(|a| a["depth_cm"].as_i64())
            .collect();
        ds.sort_unstable();
        ds
    };
    assert_eq!(depths_for("soil_moisture"), vec![40, 80]);
    assert_eq!(depths_for("temperature"), vec![40, 80]);
    assert_eq!(depths_for("battery"), vec![0]);
}
