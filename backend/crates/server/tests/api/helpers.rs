use std::sync::Arc;

use domain::{authorization::ResourceCatalog, sensor::SensorId, sensor_model::SensorModel};
use serde_json::{Value, json};
use server::{
    configuration::{AuthSettings, PluginProxySettings},
    module::Module,
    service::{ServiceError, sensor_parsers::SensorPayloadParser},
};
use testkit::test_module::{
    KEY, LEVEL_MODEL, PROBE_MODEL, THING_KIND, THING_LOAD, TestLevelParser, TestModule,
};
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness, disabled_auth_settings};
use uuid::Uuid;

pub fn test_module() -> Vec<Box<dyn Module>> {
    vec![Box::new(TestModule::new(Default::default()))]
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(test_module()).spawn().await
}

pub async fn spawn_bare() -> TestApp {
    TestAppBuilder::new(vec![]).spawn().await
}

pub async fn spawn_with_auth() -> (AuthHarness, TestApp) {
    testkit::auth::spawn_with_auth(test_module()).await
}

pub async fn spawn_app_with_plugins() -> TestApp {
    spawn_app_with_plugins_and_auth(disabled_auth_settings()).await
}

pub async fn spawn_app_with_plugins_and_auth(auth: AuthSettings) -> TestApp {
    TestAppBuilder::new(test_module())
        .auth(auth)
        .plugins()
        .spawn()
        .await
}

pub async fn spawn_app_with_plugin_proxy(proxy: PluginProxySettings) -> TestApp {
    TestAppBuilder::new(test_module())
        .plugin_proxy(proxy)
        .spawn()
        .await
}

/// The resources of this binary's build: the core plus the test module.
pub fn test_module_catalog() -> Arc<ResourceCatalog> {
    let resources = test_module()
        .iter()
        .flat_map(|module| module.resources().iter().copied())
        .collect::<Vec<_>>();
    Arc::new(ResourceCatalog::new(resources).expect("the test module declares valid resources"))
}

/// The test module switched on everywhere, so plans of it need no switch first.
pub fn planning_modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(TestModule::new(Default::default()).switched_on())]
}

pub fn planning() -> TestAppBuilder {
    TestAppBuilder::new(planning_modules())
}

pub async fn spawn_planning() -> TestApp {
    planning().spawn().await
}

pub async fn spawn_planning_with_auth() -> (AuthHarness, TestApp) {
    testkit::auth::spawn_with_auth(planning_modules()).await
}

/// Routing on, with the seeded stations unloading the test module's kind.
pub async fn spawn_planning_with_routing(streamlet_url: &str) -> TestApp {
    spawn_planning_with_routing_and_auth(streamlet_url, disabled_auth_settings()).await
}

pub async fn spawn_planning_with_routing_and_auth(
    streamlet_url: &str,
    auth: AuthSettings,
) -> TestApp {
    planning()
        .auth(auth)
        .routing(streamlet_url)
        .station_kinds(&[THING_LOAD])
        .spawn()
        .await
}

pub async fn child_org(app: &TestApp, name: &str, parent: Uuid) -> Uuid {
    let created: Value = app
        .post_json(
            "/api/v1/organizations",
            &json!({ "name": name, "parent_id": parent.to_string() }),
        )
        .await
        .json()
        .await
        .unwrap();
    Uuid::parse_str(created["id"].as_str().unwrap()).unwrap()
}

pub async fn switch(app: &TestApp, module: &str, org: Uuid, enabled: Option<bool>) {
    let res = app
        .put_json(
            &format!("/api/v1/organizations/{org}/modules"),
            &json!({ "modules": { module: enabled } }),
        )
        .await;
    assert_eq!(res.status(), 200, "{}", res.text().await.unwrap());
}

/// Creates a transporter in the root organization with the given capacities.
pub async fn create_vehicle_with(app: &TestApp, capacities: Value) -> Uuid {
    let plate = format!("FL-{}", &Uuid::now_v7().simple().to_string()[..8]);
    let res = app
        .post_json(
            "/api/v1/vehicles",
            &json!({
                "number_plate": plate,
                "description": "",
                "capacities": capacities,
                "type": "transporter",
                "model": "X",
                "availability": "available",
                "driving_license": "B",
                "height": 2.0, "width": 2.0, "length": 5.0, "weight": 3.5
            }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

/// A thing of the test module, created through its API (needs an unrestricted caller).
pub async fn create_thing(app: &TestApp, org: Uuid, label: &str) -> Uuid {
    let res = app
        .post_json(
            "/api/v1/test-module/things",
            &json!({ "organization_id": org, "label": label, "latitude": 54.79, "longitude": 9.44 }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

/// A thing written as a row, for tests whose callers hold no right on things.
pub async fn insert_thing(app: &TestApp, org: Uuid, label: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO test_module_things (id, organization_id, label, latitude, longitude)
         VALUES ($1, $2, $3, 54.79, 9.44)",
    )
    .bind(id)
    .bind(org)
    .bind(label)
    .execute(&app.db_pool)
    .await
    .expect("test fixture inserts a thing");
    id
}

/// The test module switched on, so its things take sensors without a switch first.
pub async fn spawn_active() -> TestApp {
    planning().spawn().await
}

pub fn thing_target(id: impl std::fmt::Display) -> Value {
    json!({ "target": { "module": KEY, "kind": THING_KIND, "id": id.to_string() } })
}

pub async fn model_id(app: &TestApp, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM sensor_models WHERE name = $1")
        .bind(name)
        .fetch_one(&app.db_pool)
        .await
        .expect("the test module seeds its sensor models")
}

pub async fn level_model_id(app: &TestApp) -> Uuid {
    model_id(app, LEVEL_MODEL).await
}

pub async fn probe_model_id(app: &TestApp) -> Uuid {
    model_id(app, PROBE_MODEL).await
}

pub fn sensor_body(id: &str, model_id: Uuid) -> Value {
    json!({
        "id": id,
        "sensor_type": "lorawan",
        "model_id": model_id,
        "lorawan": {
            "serial_number": "SN",
            "dev_eui": "a81758fffe0c3b52",
            "app_eui": "70b3d57ed00abcd1",
            "app_key": "00112233445566778899aabbccddeeff"
        }
    })
}

/// Registers a prepared level sensor through the API and returns its id.
pub async fn create_prepared_sensor(app: &TestApp, id: &str) -> String {
    let model_id = level_model_id(app).await;
    let r = app
        .post_json("/api/v1/sensors", &sensor_body(id, model_id))
        .await;
    assert_eq!(
        r.status().as_u16(),
        201,
        "expected sensor create to succeed"
    );
    id.to_owned()
}

/// An activated sensor of `model_id` in the root organization, written as rows.
pub async fn insert_sensor_with_model(app: &TestApp, id: &str, model_id: Uuid, activated: bool) {
    sqlx::query(
        "INSERT INTO sensors (id, activated_at, type, model_id, organization_id)
         VALUES ($1, CASE WHEN $2 THEN now() END, 'lorawan', $3, $4)",
    )
    .bind(id)
    .bind(activated)
    .bind(model_id)
    .bind(testkit::ROOT_ORG_ID)
    .execute(&app.db_pool)
    .await
    .expect("test fixture inserts a sensor");
    sqlx::query(
        "INSERT INTO sensor_lorawan (id, serial_number, dev_eui, app_eui, app_key)
         VALUES ($1, '', '', '', '')",
    )
    .bind(id)
    .execute(&app.db_pool)
    .await
    .expect("test fixture inserts the lorawan row");
}

/// Attaches the sensor to the thing as the rows the application would write; no events fire.
pub async fn attach_sensor_to_thing(app: &TestApp, sensor_id: &str, thing: Uuid) {
    sqlx::query(
        "INSERT INTO sensor_attachments (sensor_id, module_key, target_kind, target_id)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(sensor_id)
    .bind(KEY)
    .bind(THING_KIND)
    .bind(thing)
    .execute(&app.db_pool)
    .await
    .expect("test fixture attaches a sensor");
}

pub async fn sensor_model(app: &TestApp, model_id: Uuid) -> SensorModel {
    app.state
        .sensor_service
        .model_by_id(domain::Id::new(model_id))
        .await
        .expect("sensor model exists")
}

/// Runs a level payload through the test module's parser into the core service,
/// the way an MQTT uplink does.
pub async fn ingest_level(
    app: &TestApp,
    sensor_id: &str,
    centimeters: f64,
) -> Result<(), ServiceError> {
    let model = sensor_model(app, level_model_id(app).await).await;
    let ingest = TestLevelParser
        .parse(
            &model,
            &json!({ "distance_cm": centimeters }),
            SensorId::new(sensor_id).expect("valid sensor id"),
        )
        .expect("the payload is a valid level shape");
    app.state.sensor_service.ingest_reading(ingest).await
}
