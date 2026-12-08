use serde_json::{Value, json};
use uuid::Uuid;

use crate::helpers::{create_distance_sensor, create_distance_sensor_in, insert_bin, spawn_app};
use testkit::{ROOT_ORG_ID, TestApp, child_org, create_vehicle_with, set_module, switch_module};

const KEY: &str = "bins";
const WASTE: &str = "waste";

fn root() -> Uuid {
    ROOT_ORG_ID
}

pub async fn bins_app() -> TestApp {
    let app = spawn_app().await;
    switch_module(&app, KEY, root(), Some(true)).await;
    app
}

pub fn bin_body(number: &str) -> Value {
    json!({
        "number": number,
        "latitude": 54.79,
        "longitude": 9.44,
        "volume_liters": 1100.0,
        "depth_cm": 120
    })
}

pub async fn create_bin(app: &TestApp, number: &str) -> Value {
    let res = app.post_json("/api/v1/bins", &bin_body(number)).await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    res.json().await.unwrap()
}

pub fn bin_target(id: impl std::fmt::Display) -> Value {
    json!({ "target": { "module": KEY, "kind": "bin", "id": id.to_string() } })
}

pub fn id_of(bin: &Value) -> Uuid {
    bin["id"].as_str().unwrap().parse().unwrap()
}

async fn list(app: &TestApp, query: &str) -> Value {
    let res = app.get(&format!("/api/v1/bins{query}")).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
    res.json().await.unwrap()
}

fn numbers(list: &Value) -> Vec<String> {
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["number"].as_str().unwrap().to_owned())
        .collect()
}

async fn plan_with_stops(app: &TestApp, stops: &[Uuid]) -> String {
    let vehicle = create_vehicle_with(app, json!({ "cargo_volume": 6000.0 })).await;
    let res = app
        .post_json(
            "/api/v1/plans",
            &json!({
                "module": WASTE,
                "date": "2026-11-02T08:00:00Z",
                "description": "Leerung",
                "transporter_id": vehicle,
                "stops": stops,
                "user_ids": [],
                "transporter_capacity_used": true,
                "organization_id": ROOT_ORG_ID
            }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    let plan: Value = res.json().await.unwrap();
    plan["id"].as_str().unwrap().to_owned()
}

async fn stops_of(app: &TestApp, plan: &str) -> Vec<Uuid> {
    sqlx::query_scalar("SELECT stop_id FROM operation_plan_stops WHERE plan_id = $1::uuid")
        .bind(plan)
        .fetch_all(&app.db_pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_bin_can_be_created_read_and_listed() {
    let app = bins_app().await;
    let created = create_bin(&app, "AB-1").await;
    assert_eq!(created["volume_liters"], 1100.0);
    assert_eq!(created["depth_cm"], 120);
    assert_eq!(created["organization_id"], ROOT_ORG_ID.to_string());
    assert!(created["created_at"].is_string());
    assert!(created.get("fill_state").is_none());
    let got: Value = app
        .get(&format!("/api/v1/bins/{}", created["id"].as_str().unwrap()))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(got["number"], "AB-1");
    let list: Value = app.get("/api/v1/bins").await.json().await.unwrap();
    assert_eq!(list["data"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn creating_a_bin_writes_no_state_row() {
    let app = bins_app().await;
    switch_module(&app, WASTE, root(), Some(true)).await;
    create_bin(&app, "AB-1").await;
    let states: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM waste_bin_states")
        .fetch_one(&app.db_pool)
        .await
        .unwrap();
    assert_eq!(states, 0);
}

#[tokio::test]
async fn a_bin_number_is_unique_within_an_organization() {
    let app = bins_app().await;
    create_bin(&app, "AB-1").await;
    let res = app.post_json("/api/v1/bins", &bin_body("AB-1")).await;
    assert_eq!(res.status(), 409);
    assert_eq!(
        res.json::<Value>().await.unwrap()["code"],
        "bins.bin.number_taken"
    );
}

#[tokio::test]
async fn renaming_onto_a_taken_number_is_a_conflict() {
    let app = bins_app().await;
    create_bin(&app, "AB-1").await;
    let second = create_bin(&app, "AB-2").await;
    let res = app
        .put_json(
            &format!("/api/v1/bins/{}", id_of(&second)),
            &bin_body("AB-1"),
        )
        .await;
    assert_eq!(res.status(), 409);
    assert_eq!(
        res.json::<Value>().await.unwrap()["code"],
        "bins.bin.number_taken"
    );
}

#[tokio::test]
async fn a_bin_can_be_updated() {
    let app = bins_app().await;
    let bin = create_bin(&app, "AB-1").await;
    let res = app
        .put_json(
            &format!("/api/v1/bins/{}", id_of(&bin)),
            &json!({
                "number": "AB-9",
                "latitude": 54.8,
                "longitude": 9.45,
                "volume_liters": 240.0,
                "depth_cm": 90
            }),
        )
        .await;
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["number"], "AB-9");
    assert_eq!(body["volume_liters"], 240.0);
    assert_eq!(body["depth_cm"], 90);
    assert_eq!(body["latitude"], 54.8);
}

#[tokio::test]
async fn writes_are_refused_where_the_module_is_off() {
    let app = spawn_app().await;
    let res = app.post_json("/api/v1/bins", &bin_body("AB-1")).await;
    assert_eq!(res.status(), 403);
    assert_eq!(
        res.json::<Value>().await.unwrap()["code"],
        "module.disabled"
    );
}

#[tokio::test]
async fn the_list_hides_bins_where_the_module_is_off() {
    let app = bins_app().await;
    let child = child_org(&app, "Ohne Behälter", root()).await;
    switch_module(&app, KEY, child, Some(false)).await;
    create_bin(&app, "AB-1").await;
    let hidden = insert_bin(&app, "HIDDEN-1", child).await;

    assert_eq!(numbers(&list(&app, "").await), ["AB-1"]);
    assert_eq!(
        app.get(&format!("/api/v1/bins/{hidden}")).await.status(),
        404
    );
}

#[tokio::test]
async fn an_invalid_depth_is_rejected() {
    let app = bins_app().await;
    let mut body = bin_body("AB-1");
    body["depth_cm"] = json!(0);
    let res = app.post_json("/api/v1/bins", &body).await;
    assert_eq!(res.status(), 400);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["code"], "request.validation_failed");
    assert_eq!(body["validation"]["field"], "bins.bin.depth");
}

#[tokio::test]
async fn the_list_searches_by_number_and_pages() {
    let app = bins_app().await;
    for n in ["AB-1", "AB-2", "XY-1"] {
        create_bin(&app, n).await;
    }
    assert_eq!(numbers(&list(&app, "?number=ab").await), ["AB-1", "AB-2"]);
    let page = list(&app, "?page=2&per_page=2").await;
    assert_eq!(numbers(&page), ["XY-1"]);
    assert_eq!(page["pagination"]["total_records"], 3);
}

#[tokio::test]
async fn a_bin_without_sensor_moves_to_another_organization() {
    let app = bins_app().await;
    let child = child_org(&app, "Bauhof", root()).await;
    set_module(&app, child, KEY, true, true).await;
    let bin = create_bin(&app, "AB-1").await;
    let res = app
        .patch_json(
            &format!("/api/v1/bins/{}/organization", id_of(&bin)),
            &json!({ "organization_id": child }),
        )
        .await;
    assert_eq!(res.status(), 204);
    let got: Value = app
        .get(&format!("/api/v1/bins/{}", id_of(&bin)))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(got["organization_id"], child.to_string());
}

#[tokio::test]
async fn a_bin_can_be_deleted() {
    let app = bins_app().await;
    let bin = create_bin(&app, "AB-1").await;
    let url = format!("/api/v1/bins/{}", id_of(&bin));
    assert_eq!(app.delete(&url).await.status(), 204);
    assert_eq!(app.get(&url).await.status(), 404);
}

#[tokio::test]
async fn deleting_a_bin_releases_its_sensor_removes_it_from_plans_and_drops_comments() {
    let app = bins_app().await;
    switch_module(&app, WASTE, root(), Some(true)).await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let other = id_of(&create_bin(&app, "AB-2").await);

    let sensor = create_distance_sensor(&app, "eui-bin-1").await;
    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &bin_target(bin),
        )
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());

    let res = app
        .post_json(
            &format!("/api/v1/targets/bins/bin/{bin}/comments"),
            &json!({ "body": "Deckel klemmt" }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());

    let plan = plan_with_stops(&app, &[bin, other]).await;

    assert_eq!(
        app.delete(&format!("/api/v1/bins/{bin}")).await.status(),
        204
    );

    let sensor: Value = app
        .get(&format!("/api/v1/sensors/{sensor}"))
        .await
        .json()
        .await
        .unwrap();
    assert!(sensor["target"].is_null());

    let plan: Value = app
        .get(&format!("/api/v1/plans/{plan}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(plan["stops"], json!([other]));

    let comments: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM comments
         WHERE subject_type = 'target' AND target_kind = 'bin' AND subject_id = $1",
    )
    .bind(bin)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(comments, 0);
}

#[tokio::test]
async fn deleting_a_bin_removes_it_from_a_planned_tour_even_with_waste_off() {
    let app = bins_app().await;
    switch_module(&app, WASTE, root(), Some(true)).await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let other = id_of(&create_bin(&app, "AB-2").await);
    let plan = plan_with_stops(&app, &[bin, other]).await;
    switch_module(&app, WASTE, root(), Some(false)).await;

    assert_eq!(
        app.delete(&format!("/api/v1/bins/{bin}")).await.status(),
        204
    );

    assert_eq!(stops_of(&app, &plan).await, [other]);
}

#[tokio::test]
async fn transferring_a_bin_moves_its_sensor_along() {
    let app = bins_app().await;
    let child = child_org(&app, "Bauhof", root()).await;
    set_module(&app, child, KEY, true, true).await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let sensor = create_distance_sensor(&app, "eui-bin-2").await;
    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &bin_target(bin),
        )
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());

    let res = app
        .patch_json(
            &format!("/api/v1/bins/{bin}/organization"),
            &json!({ "organization_id": child }),
        )
        .await;
    assert_eq!(res.status(), 204);

    let got: Value = app
        .get(&format!("/api/v1/bins/{bin}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(got["organization_id"], child.to_string());
    assert_eq!(got["sensor_id"], sensor);

    let sensor: Value = app
        .get(&format!("/api/v1/sensors/{sensor}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(sensor["organization_id"], child.to_string());
    assert_eq!(sensor["target"]["id"], bin.to_string());
}

#[tokio::test]
async fn statistics_count_bins() {
    let app = bins_app().await;
    create_bin(&app, "AB-1").await;

    let body: Value = app
        .get("/api/v1/info/statistics")
        .await
        .json()
        .await
        .unwrap();

    let entry = body["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["module"] == KEY && m["kind"] == "bin")
        .unwrap_or_else(|| panic!("no bins entry in {body}"));
    assert_eq!(entry["count"], 1);
}

/// Bins stand on their own: a tenant without waste manages them end to end.
#[tokio::test]
async fn a_tenant_with_only_bins_manages_bins() {
    let app = spawn_app().await;
    let tenant = child_org(&app, "Nur Behälter", root()).await;
    let depot = child_org(&app, "Hof", tenant).await;
    set_module(&app, tenant, KEY, true, true).await;
    set_module(&app, tenant, WASTE, false, false).await;

    let mut body = bin_body("AB-1");
    body["organization_id"] = json!(tenant);
    let res = app.post_json("/api/v1/bins", &body).await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    let bin = id_of(&res.json().await.unwrap());

    let mut update = bin_body("AB-2");
    update["volume_liters"] = json!(240.0);
    let res = app.put_json(&format!("/api/v1/bins/{bin}"), &update).await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());

    assert_eq!(
        numbers(&list(&app, &format!("?organization_id={tenant}")).await),
        ["AB-2"]
    );

    let sensor = create_distance_sensor_in(&app, "eui-tenant-bin", Some(tenant)).await;
    let res = app
        .post_json(
            &format!("/api/v1/sensors/{sensor}/activate"),
            &bin_target(bin),
        )
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());

    let res = app
        .post_json(
            &format!("/api/v1/targets/bins/bin/{bin}/comments"),
            &json!({ "body": "Steht schief" }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());

    let res = app
        .patch_json(
            &format!("/api/v1/bins/{bin}/organization"),
            &json!({ "organization_id": depot }),
        )
        .await;
    assert_eq!(res.status(), 204, "{}", res.text().await.unwrap());

    assert_eq!(
        app.delete(&format!("/api/v1/bins/{bin}")).await.status(),
        204
    );
    assert_eq!(app.get(&format!("/api/v1/bins/{bin}")).await.status(), 404);
}
