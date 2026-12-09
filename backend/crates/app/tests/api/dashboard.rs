use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use testkit::{ROOT_ORG_ID, TestApp, auth::AuthHarness, insert_org, seed_user_in_org, set_module};
use uuid::Uuid;

use crate::helpers::spawn_with_auth;

const SCOPE_HEADER: &str = "X-Organization-Scope";

const ALL_READ: [&str; 6] = [
    "sensor:read",
    "tree:read",
    "vehicle:read",
    "start_point:read",
    "tree_cluster:read",
    "waste_bin:read",
];

struct Tenant {
    id: Uuid,
    token: String,
}

async fn tenant(harness: &AuthHarness, app: &TestApp, name: &str, permissions: &[&str]) -> Tenant {
    let id = insert_org(app, ROOT_ORG_ID, name).await;
    for key in ["trees", "irrigation", "bins", "waste"] {
        set_module(app, id, key, true, true).await;
    }
    let (_, token) = seed_user_in_org(harness, app, id, "Dashboard-Rolle", permissions).await;
    Tenant { id, token }
}

async fn dashboard(app: &TestApp, token: &str, scope: Option<Uuid>) -> Value {
    let mut request = reqwest::Client::new()
        .get(format!("{}/api/v1/dashboard", app.address))
        .bearer_auth(token);
    if let Some(scope) = scope {
        request = request.header(SCOPE_HEADER, scope.to_string());
    }
    let response = request.send().await.unwrap();
    assert_eq!(response.status(), 200);
    response.json().await.unwrap()
}

async fn insert_cluster(
    app: &TestApp,
    org: Uuid,
    name: &str,
    status: &str,
    tree_statuses: &[&str],
) {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO irrigation_clusters (id, name, address, description, moisture_level, watering_status, organization_id)
         VALUES ($1, $2, '', '', 0, $3::irrigation_watering_status, $4)",
    )
    .bind(id)
    .bind(name)
    .bind(status)
    .bind(org)
    .execute(&app.db_pool)
    .await
    .unwrap();
    for (n, tree_status) in tree_statuses.iter().enumerate() {
        let tree = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO trees (id, planting_year, species, number, latitude, longitude, geometry, organization_id)
             VALUES ($1, 2020, 'Eiche', $2, 54.79, 9.45, ST_SetSRID(ST_MakePoint(9.45, 54.79), 4326), $3)",
        )
        .bind(tree)
        .bind(format!("{name}-{n}"))
        .bind(org)
        .execute(&app.db_pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO irrigation_tree_states (tree_id, cluster_id, watering_status)
             VALUES ($1, $2, $3::irrigation_watering_status)",
        )
        .bind(tree)
        .bind(id)
        .bind(tree_status)
        .execute(&app.db_pool)
        .await
        .unwrap();
    }
}

async fn insert_bin(app: &TestApp, org: Uuid, number: &str, fill: f64) {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO bins (id, number, latitude, longitude, geometry, volume_liters, depth_cm, organization_id)
         VALUES ($1, $2, 54.79, 9.44, ST_SetSRID(ST_MakePoint(9.44, 54.79), 4326), 1100, 120, $3)",
    )
    .bind(id)
    .bind(number)
    .bind(org)
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO waste_bin_states (bin_id, fill_fraction, fill_measured_at) VALUES ($1, $2, now())",
    )
    .bind(id)
    .bind(fill)
    .execute(&app.db_pool)
    .await
    .unwrap();
}

async fn insert_sensor(app: &TestApp, org: Uuid, id: &str, last_reading_ago: Option<Duration>) {
    let model_id: Uuid = sqlx::query_scalar("SELECT id FROM sensor_models WHERE name = 'GES-1000'")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO sensors (id, activated_at, type, model_id, organization_id)
         VALUES ($1, now() - interval '30 days', 'lorawan', $2, $3)",
    )
    .bind(id)
    .bind(model_id)
    .bind(org)
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sensor_lorawan (id, serial_number, dev_eui, app_eui, app_key) VALUES ($1, '', '', '', '')",
    )
    .bind(id)
    .execute(&app.db_pool)
    .await
    .unwrap();
    if let Some(ago) = last_reading_ago {
        let at = (SystemTime::now() - ago)
            .duration_since(UNIX_EPOCH)
            .unwrap();
        let reading_id = Uuid::new_v7(uuid::Timestamp::from_unix(uuid::NoContext, at.as_secs(), 0));
        sqlx::query(
            "INSERT INTO sensor_data (id, sensor_id, data, updated_at)
             VALUES ($1, $2, '{}', (now() - make_interval(secs => $3)) AT TIME ZONE 'UTC')",
        )
        .bind(reading_id)
        .bind(id)
        .bind(ago.as_secs_f64())
        .execute(&app.db_pool)
        .await
        .unwrap();
    }
}

async fn insert_station(app: &TestApp, org: Uuid, name: &str) {
    sqlx::query(
        "INSERT INTO depots (id, name, latitude, longitude, geometry, organization_id)
         VALUES ($1, $2, 54.7, 9.4, ST_SetSRID(ST_MakePoint(9.4, 54.7), 4326), $3)",
    )
    .bind(Uuid::now_v7())
    .bind(name)
    .bind(org)
    .execute(&app.db_pool)
    .await
    .unwrap();
}

fn rows_of<'a>(body: &'a Value, part: &str, module: Option<&str>) -> Vec<&'a Value> {
    body[part]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| match module {
            Some(key) => row["module"] == key,
            None => row["module"].is_null(),
        })
        .collect()
}

fn total(body: &Value, module: Option<&str>, kind: &str) -> Option<i64> {
    rows_of(body, "totals", module)
        .into_iter()
        .find(|row| row["kind"] == kind)
        .map(|row| row["count"].as_i64().unwrap())
}

fn figure(body: &Value, module: Option<&str>, kind: &str) -> Option<i64> {
    rows_of(body, "figures", module)
        .into_iter()
        .find(|row| row["kind"] == kind)
        .map(|row| row["count"].as_i64().unwrap())
}

fn labels(body: &Value) -> Vec<&str> {
    body["attention"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["label"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn dashboard_ranks_across_modules() {
    let (harness, app) = spawn_with_auth().await;
    let t = tenant(&harness, &app, "Mandant", &ALL_READ).await;
    let mut hafen = vec!["bad"; 7];
    hafen.extend(["good", "good"]);
    insert_cluster(&app, t.id, "Am Hafen", "bad", &hafen).await;
    insert_bin(&app, t.id, "B-1", 0.96).await;
    insert_sensor(
        &app,
        t.id,
        "eui-reported",
        Some(Duration::from_secs(48 * 3600)),
    )
    .await;
    insert_sensor(&app, t.id, "eui-silent", None).await;
    insert_sensor(&app, t.id, "eui-online", Some(Duration::from_secs(300))).await;

    let body = dashboard(&app, &t.token, None).await;

    assert_eq!(
        labels(&body),
        ["B-1", "Am Hafen", "eui-silent", "eui-reported"]
    );
    let items = body["attention"].as_array().unwrap();
    assert_eq!(items[0]["module"], "waste");
    assert_eq!(items[0]["severity"], "critical");
    assert_eq!(items[0]["target"]["kind"], "bin");
    assert_eq!(items[0]["reason_code"], "bin_full");
    assert_eq!(items[0]["reason_values"]["percent"], 96);
    assert!((items[0]["weight"].as_f64().unwrap() - 0.96).abs() < 1e-9);

    assert_eq!(items[1]["module"], "irrigation");
    assert_eq!(items[1]["severity"], "critical");
    assert_eq!(items[1]["target"]["kind"], "cluster");
    assert_eq!(items[1]["reason_code"], "cluster_dry");
    assert_eq!(items[1]["reason_values"]["affected"], 7);
    assert_eq!(items[1]["reason_values"]["total"], 9);
    assert!((items[1]["weight"].as_f64().unwrap() - 7.0 / 9.0).abs() < 1e-9);

    assert!(items[2]["module"].is_null());
    assert!(items[2]["target"].is_null());
    assert_eq!(items[2]["sensor_id"], "eui-silent");
    assert_eq!(items[2]["severity"], "warning");
    assert_eq!(items[2]["reason_code"], "sensor_never_reported");
    assert_eq!(items[2]["weight"].as_f64().unwrap(), 1.0);
    assert!(items[2]["reason_values"].as_object().unwrap().is_empty());
    assert_eq!(items[3]["reason_code"], "sensor_offline");
    assert_eq!(items[3]["sensor_id"], "eui-reported");
    assert_eq!(items[3]["reason_values"]["hours"], 48);

    assert_eq!(figure(&body, None, "sensor_offline"), Some(2));
    assert_eq!(figure(&body, Some("irrigation"), "cluster_bad"), Some(1));
    assert_eq!(figure(&body, Some("irrigation"), "cluster_moderate"), None);
    assert_eq!(figure(&body, Some("waste"), "bin_full"), Some(1));
    assert_eq!(total(&body, Some("trees"), "tree"), Some(9));
    assert_eq!(total(&body, Some("irrigation"), "cluster"), Some(1));
    assert_eq!(total(&body, Some("bins"), "bin"), Some(1));
    assert_eq!(total(&body, None, "sensor"), Some(3));
    assert_eq!(total(&body, None, "vehicle"), Some(0));
}

#[tokio::test]
async fn dashboard_lists_the_fullest_bins_when_more_than_the_limit_are_full() {
    let (harness, app) = spawn_with_auth().await;
    let t = tenant(&harness, &app, "Mandant", &ALL_READ).await;
    for i in 0..8 {
        insert_bin(&app, t.id, &format!("B-{i}"), 0.82 + 0.02 * f64::from(i)).await;
    }
    insert_bin(&app, t.id, "B-leer", 0.1).await;

    let body = dashboard(&app, &t.token, None).await;

    assert_eq!(figure(&body, Some("waste"), "bin_full"), Some(8));
    assert_eq!(total(&body, Some("bins"), "bin"), Some(9));
    assert_eq!(labels(&body), ["B-7", "B-6", "B-5", "B-4", "B-3", "B-2"]);
}

#[tokio::test]
async fn dashboard_respects_the_scope() {
    let (harness, app) = spawn_with_auth().await;
    let t = tenant(&harness, &app, "Mandant", &ALL_READ).await;
    let firma_a = insert_org(&app, t.id, "Firma A").await;
    let firma_b = insert_org(&app, t.id, "Firma B").await;
    insert_cluster(&app, firma_a, "Cluster A", "bad", &["bad"]).await;
    insert_cluster(&app, firma_b, "Cluster B", "bad", &["bad"]).await;
    insert_bin(&app, firma_a, "BIN-A", 0.9).await;
    insert_bin(&app, firma_b, "BIN-B", 0.9).await;
    insert_sensor(&app, firma_a, "eui-a", None).await;
    insert_sensor(&app, firma_b, "eui-b", None).await;

    let unscoped = dashboard(&app, &t.token, None).await;
    assert_eq!(labels(&unscoped).len(), 6);
    assert_eq!(total(&unscoped, Some("irrigation"), "cluster"), Some(2));

    let scoped = dashboard(&app, &t.token, Some(firma_a)).await;
    let mut seen = labels(&scoped);
    seen.sort_unstable();
    assert_eq!(seen, ["BIN-A", "Cluster A", "eui-a"]);
    assert_eq!(total(&scoped, Some("irrigation"), "cluster"), Some(1));
    assert_eq!(total(&scoped, Some("bins"), "bin"), Some(1));
    assert_eq!(total(&scoped, None, "sensor"), Some(1));
    assert_eq!(figure(&scoped, Some("waste"), "bin_full"), Some(1));
    assert_eq!(figure(&scoped, None, "sensor_offline"), Some(1));
}

#[tokio::test]
async fn dashboard_hides_a_switched_off_module() {
    let (harness, app) = spawn_with_auth().await;
    let t = tenant(&harness, &app, "Mandant", &ALL_READ).await;
    insert_cluster(&app, t.id, "Am Hafen", "bad", &["bad"]).await;
    insert_bin(&app, t.id, "B-1", 0.96).await;
    set_module(&app, t.id, "waste", true, false).await;

    let body = dashboard(&app, &t.token, None).await;

    assert!(rows_of(&body, "figures", Some("waste")).is_empty());
    assert!(rows_of(&body, "attention", Some("waste")).is_empty());
    assert!(rows_of(&body, "totals", Some("waste")).is_empty());
    assert_eq!(total(&body, Some("bins"), "bin"), Some(1));
    assert_eq!(labels(&body), ["Am Hafen"]);
    assert_eq!(total(&body, Some("irrigation"), "cluster"), Some(1));
}

#[tokio::test]
async fn dashboard_hides_a_module_without_read_right() {
    let (harness, app) = spawn_with_auth().await;
    let t = tenant(
        &harness,
        &app,
        "Mandant",
        &["sensor:read", "waste_bin:read"],
    )
    .await;
    insert_cluster(&app, t.id, "Am Hafen", "bad", &["bad"]).await;
    insert_bin(&app, t.id, "B-1", 0.96).await;

    let body = dashboard(&app, &t.token, None).await;

    assert!(rows_of(&body, "figures", Some("irrigation")).is_empty());
    assert!(rows_of(&body, "attention", Some("irrigation")).is_empty());
    assert!(rows_of(&body, "totals", Some("irrigation")).is_empty());
    assert_eq!(labels(&body), ["B-1"]);
    assert_eq!(total(&body, None, "vehicle"), None);
    assert_eq!(total(&body, None, "station"), None);
}

#[tokio::test]
async fn dashboard_counts_parent_stations() {
    let (harness, app) = spawn_with_auth().await;
    let t = tenant(&harness, &app, "Mandant", &ALL_READ).await;
    let sibling = tenant(&harness, &app, "Nachbar", &ALL_READ).await;
    insert_station(&app, ROOT_ORG_ID, "Zentraldepot").await;
    insert_station(&app, sibling.id, "Depot Nachbar").await;

    let body = dashboard(&app, &t.token, None).await;

    assert_eq!(total(&body, None, "station"), Some(1));
}
