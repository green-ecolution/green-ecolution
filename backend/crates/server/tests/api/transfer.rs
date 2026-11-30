use serde_json::json;
use uuid::Uuid;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method, matchers::path};

use crate::helpers::{
    insert_thing, level_model_id, spawn_active, spawn_active_with_auth, spawn_active_with_routing,
    thing_target,
};
use testkit::TestApp;
use testkit::test_module::THING_LOAD;

const ROOT_ORG: &str = "01980000-0000-7000-8000-000000000001";
const TBZ_ORG: &str = "01980000-0000-7000-8000-000000000002";
const SUB_ORG: &str = "01980000-0000-7000-8000-000000000003";

/// Returns the sibling org's id (parented directly at root, alongside TBZ).
async fn insert_org_tree(app: &TestApp) -> Uuid {
    sqlx::query!(
        "INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, 'TBZ')",
        Uuid::parse_str(TBZ_ORG).unwrap(),
        Uuid::parse_str(ROOT_ORG).unwrap(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        "INSERT INTO organizations (id, parent_id, name) VALUES ($1, $2, 'TBZ Unter-Org')",
        Uuid::parse_str(SUB_ORG).unwrap(),
        Uuid::parse_str(TBZ_ORG).unwrap(),
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query_scalar!(
        r#"INSERT INTO organizations (id, parent_id, name) VALUES (gen_random_uuid(), $1::uuid, $2) RETURNING id"#,
        Uuid::parse_str(ROOT_ORG).unwrap(),
        "Geschwister-Org",
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap()
}

async fn mock_streamlet() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/solve"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    server
}

fn sensor_payload(id: &str, model_id: Uuid, org: &str) -> serde_json::Value {
    json!({
        "id": id,
        "sensor_type": "lorawan",
        "model_id": model_id,
        "organization_id": org,
        "lorawan": {
            "serial_number": "SN-TRANSFER",
            "dev_eui": "a81758fffe0c3b52",
            "app_eui": "70b3d57ed00abcd1",
            "app_key": "00112233445566778899aabbccddeeff"
        }
    })
}

async fn create_sensor(app: &TestApp, id: &str, org: &str) {
    let model_id = level_model_id(app).await;
    let resp = app
        .post_json("/api/v1/sensors", &sensor_payload(id, model_id, org))
        .await;
    assert_eq!(resp.status(), 201);
}

async fn create_thing(app: &TestApp, org: &str) -> Uuid {
    insert_thing(app, Uuid::parse_str(org).unwrap(), "Übertragungs-Ding").await
}

async fn activate_sensor(app: &TestApp, sensor_id: &str, thing: Uuid) {
    let resp = app
        .post_json(
            &format!("/api/v1/sensors/{sensor_id}/activate"),
            &thing_target(thing),
        )
        .await;
    assert_eq!(resp.status(), 200);
}

#[tokio::test]
async fn transfer_bound_sensor_directly_returns_409() {
    let app = spawn_active().await;
    insert_org_tree(&app).await;

    let sensor_id = "eui-transfer-c";
    create_sensor(&app, sensor_id, TBZ_ORG).await;
    let thing = create_thing(&app, TBZ_ORG).await;
    activate_sensor(&app, sensor_id, thing).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/sensors/{sensor_id}/organization"),
            &json!({ "organization_id": SUB_ORG }),
        )
        .await;
    assert_eq!(resp.status(), 409);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "conflict.sensor_bound_to_target");
}

#[tokio::test]
async fn transfer_unbound_sensor_returns_204() {
    let app = spawn_active().await;
    insert_org_tree(&app).await;

    let sensor_id = "eui-transfer-d";
    create_sensor(&app, sensor_id, TBZ_ORG).await;

    let resp = app
        .patch_json(
            &format!("/api/v1/sensors/{sensor_id}/organization"),
            &json!({ "organization_id": SUB_ORG }),
        )
        .await;
    assert_eq!(resp.status(), 204);

    let sensor_resp = app.get(&format!("/api/v1/sensors/{sensor_id}")).await;
    let sensor: serde_json::Value = sensor_resp.json().await.unwrap();
    assert_eq!(sensor["organization_id"], SUB_ORG);
}

fn vehicle_payload(plate: &str, org: Option<&str>) -> serde_json::Value {
    let mut payload = json!({
        "number_plate": plate,
        "description": "Testfahrzeug",
        "capacities": { THING_LOAD: 5000.0 },
        "model": "MAN TGS",
        "availability": "available",
        "type": "transporter",
        "driving_license": "C",
        "height": 3.2,
        "width": 2.5,
        "length": 8.0,
        "weight": 12000.0,
    });
    if let Some(org) = org {
        payload["organization_id"] = json!(org);
    }
    payload
}

#[tokio::test]
async fn transfer_vehicle_returns_204_and_changes_organization() {
    let app = spawn_active().await;
    insert_org_tree(&app).await;

    let resp = app
        .post_json(
            "/api/v1/vehicles",
            &vehicle_payload("FL-TRANSFER 1", Some(TBZ_ORG)),
        )
        .await;
    assert_eq!(resp.status(), 201);
    let vehicle: serde_json::Value = resp.json().await.unwrap();
    let vehicle_id = vehicle["id"].as_str().unwrap();

    let resp = app
        .patch_json(
            &format!("/api/v1/vehicles/{vehicle_id}/organization"),
            &json!({ "organization_id": SUB_ORG }),
        )
        .await;
    assert_eq!(resp.status(), 204);

    let vehicle_resp = app.get(&format!("/api/v1/vehicles/{vehicle_id}")).await;
    let vehicle: serde_json::Value = vehicle_resp.json().await.unwrap();
    assert_eq!(vehicle["organization_id"], SUB_ORG);
}

fn start_point_payload(name: &str, lat: f64, lon: f64, org: &str) -> serde_json::Value {
    json!({ "name": name, "lat": lat, "lon": lon, "replenishes": [], "organization_id": org })
}

#[tokio::test]
async fn transfer_default_start_point_clears_default_and_leaves_target_default_untouched() {
    let streamlet = mock_streamlet().await;
    let app = spawn_active_with_routing(&streamlet.uri()).await;
    insert_org_tree(&app).await;

    let source: serde_json::Value = app
        .post_json(
            "/api/v1/routing/start-points",
            &start_point_payload("Depot TBZ", 54.7, 9.4, TBZ_ORG),
        )
        .await
        .json()
        .await
        .unwrap();
    let source_id = source["id"].as_str().unwrap();
    let resp = app
        .post_json(
            &format!("/api/v1/routing/start-points/{source_id}/default"),
            &json!({}),
        )
        .await;
    assert_eq!(resp.status(), 204);

    let target_default: serde_json::Value = app
        .post_json(
            "/api/v1/routing/start-points",
            &start_point_payload("Depot Unter-Org", 54.75, 9.42, SUB_ORG),
        )
        .await
        .json()
        .await
        .unwrap();
    let target_default_id = target_default["id"].as_str().unwrap();
    let resp = app
        .post_json(
            &format!("/api/v1/routing/start-points/{target_default_id}/default"),
            &json!({}),
        )
        .await;
    assert_eq!(resp.status(), 204);

    let resp = app
        .patch_json(
            &format!("/api/v1/routing/start-points/{source_id}/organization"),
            &json!({ "organization_id": SUB_ORG }),
        )
        .await;
    assert_eq!(resp.status(), 204);

    let (source_org, source_default): (Uuid, bool) =
        sqlx::query_as("SELECT organization_id, is_default FROM depots WHERE id = $1")
            .bind(Uuid::parse_str(source_id).unwrap())
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert_eq!(source_org, Uuid::parse_str(SUB_ORG).unwrap());
    assert!(
        !source_default,
        "transferred depot must lose its default status"
    );

    let target_default_still: bool =
        sqlx::query_scalar("SELECT is_default FROM depots WHERE id = $1")
            .bind(Uuid::parse_str(target_default_id).unwrap())
            .fetch_one(&app.db_pool)
            .await
            .unwrap();
    assert!(
        target_default_still,
        "the target org's own default must remain untouched"
    );
}

/// Seeds an admin-copy role (full permission set) in `org_id` and a user
/// holding it.
async fn seed_admin(harness: &testkit::auth::AuthHarness, app: &TestApp, org_id: Uuid) -> String {
    let role_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO roles (id, organization_id, name, permissions)
           SELECT gen_random_uuid(), $1, 'Org-Admin', permissions FROM roles WHERE id = '01980000-0000-7000-8000-0000000000a1'
           RETURNING id"#,
        org_id
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    let user_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO user_profiles (id, organization_id) VALUES ($1, $2)"#,
        user_id,
        org_id
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO role_assignments (user_id, role_id) VALUES ($1, $2)"#,
        user_id,
        role_id
    )
    .execute(&app.db_pool)
    .await
    .unwrap();
    harness.sign_token(json!({ "sub": user_id.to_string() }))
}

async fn create_vehicle_as(app: &TestApp, token: &str, plate: &str, org: &str) -> String {
    let resp = reqwest::Client::new()
        .post(format!("{}/api/v1/vehicles", app.address))
        .bearer_auth(token)
        .json(&vehicle_payload(plate, Some(org)))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let vehicle: serde_json::Value = resp.json().await.unwrap();
    vehicle["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn transfer_requires_update_permission_in_the_target_organization() {
    let (harness, app) = spawn_active_with_auth().await;
    let sibling_org = insert_org_tree(&app).await;

    let admin_token = seed_admin(&harness, &app, Uuid::parse_str(TBZ_ORG).unwrap()).await;
    let vehicle_id = create_vehicle_as(&app, &admin_token, "FL-TRANSFER E", TBZ_ORG).await;

    // The admin has vehicle:update in TBZ_ORG (source) and its subtree, but
    // the sibling org sits outside that subtree, so the target-org check fails.
    let resp = reqwest::Client::new()
        .patch(format!(
            "{}/api/v1/vehicles/{vehicle_id}/organization",
            app.address
        ))
        .bearer_auth(&admin_token)
        .json(&json!({ "organization_id": sibling_org }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[tokio::test]
async fn transfer_vehicle_invisible_to_foreign_org_returns_404() {
    let (harness, app) = spawn_active_with_auth().await;
    let sibling_org = insert_org_tree(&app).await;

    let admin_token = seed_admin(&harness, &app, Uuid::parse_str(TBZ_ORG).unwrap()).await;
    let vehicle_id = create_vehicle_as(&app, &admin_token, "FL-TRANSFER F", TBZ_ORG).await;

    // The sibling org's admin has vehicle:update, just not over TBZ_ORG's
    // subtree — the vehicle must be indistinguishable from a missing one.
    let foreign_admin_token = seed_admin(&harness, &app, sibling_org).await;
    let resp = reqwest::Client::new()
        .patch(format!(
            "{}/api/v1/vehicles/{vehicle_id}/organization",
            app.address
        ))
        .bearer_auth(&foreign_admin_token)
        .json(&json!({ "organization_id": sibling_org }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "invisible vehicle must read as 404");
}

/// Delegation-via-transfer acceptance test: the parent org (TBZ) keeps
/// unrestricted read/write/transfer control over resources owned by a child
/// org (the contracted company) purely through its subtree-scoped grant —
/// no share of any kind is involved.
#[tokio::test]
async fn parent_admin_manages_and_transfers_child_org_vehicles_via_subtree_grant() {
    let (harness, app) = spawn_active_with_auth().await;
    insert_org_tree(&app).await;

    let admin_token = seed_admin(&harness, &app, Uuid::parse_str(TBZ_ORG).unwrap()).await;
    let client = reqwest::Client::new();

    // A vehicle owned by the child org — the TBZ admin's grant is rooted at
    // TBZ_ORG but reaches SUB_ORG as its subtree.
    let child_vehicle_id = create_vehicle_as(&app, &admin_token, "FL-DELEGATION 1", SUB_ORG).await;

    let get_resp = client
        .get(format!(
            "{}/api/v1/vehicles/{child_vehicle_id}",
            app.address
        ))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    assert_eq!(
        get_resp.status(),
        200,
        "TBZ admin must read the child vehicle"
    );

    let update_resp = client
        .put(format!(
            "{}/api/v1/vehicles/{child_vehicle_id}",
            app.address
        ))
        .bearer_auth(&admin_token)
        .json(&vehicle_payload("FL-DELEGATION 1A", None))
        .send()
        .await
        .unwrap();
    assert_eq!(
        update_resp.status(),
        200,
        "TBZ admin must update the child vehicle"
    );

    let delete_resp = client
        .delete(format!(
            "{}/api/v1/vehicles/{child_vehicle_id}",
            app.address
        ))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    assert_eq!(
        delete_resp.status(),
        204,
        "TBZ admin must delete the child vehicle"
    );

    // A second child-org vehicle, transferred unilaterally back to TBZ.
    let vehicle_id = create_vehicle_as(&app, &admin_token, "FL-DELEGATION 2", SUB_ORG).await;

    let transfer_resp = client
        .patch(format!(
            "{}/api/v1/vehicles/{vehicle_id}/organization",
            app.address
        ))
        .bearer_auth(&admin_token)
        .json(&json!({ "organization_id": TBZ_ORG }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        transfer_resp.status(),
        204,
        "TBZ admin must transfer the child vehicle back unilaterally"
    );

    let after_transfer: serde_json::Value = client
        .get(format!("{}/api/v1/vehicles/{vehicle_id}", app.address))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(after_transfer["organization_id"], TBZ_ORG);
}

#[tokio::test]
async fn transfer_with_target_moves_a_bound_sensor_and_keeps_it_attached() {
    let app = spawn_active().await;
    insert_org_tree(&app).await;

    let sensor_id = "eui-transfer-with-target";
    create_sensor(&app, sensor_id, TBZ_ORG).await;
    let thing = create_thing(&app, TBZ_ORG).await;
    activate_sensor(&app, sensor_id, thing).await;

    app.state
        .sensor_service
        .transfer_with_target(
            &domain::sensor::SensorId::new(sensor_id).unwrap(),
            domain::Id::new(Uuid::parse_str(SUB_ORG).unwrap()),
        )
        .await
        .expect("a bound sensor moves along with its target");

    let sensor: serde_json::Value = app
        .get(&format!("/api/v1/sensors/{sensor_id}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(sensor["organization_id"], SUB_ORG);
    assert_eq!(sensor["target"]["id"], thing.to_string());
}

#[tokio::test]
async fn transfer_with_target_of_an_unknown_sensor_is_not_found() {
    let app = spawn_active().await;
    insert_org_tree(&app).await;

    let result = app
        .state
        .sensor_service
        .transfer_with_target(
            &domain::sensor::SensorId::new("eui-transfer-missing").unwrap(),
            domain::Id::new(Uuid::parse_str(SUB_ORG).unwrap()),
        )
        .await;

    assert!(matches!(
        result,
        Err(server::service::ServiceError::Repository(
            domain::RepositoryError::NotFound
        ))
    ));
}
