use serde_json::{Value, json};
use server::{configuration::AuthSettings, module::Module};
use testkit::test_module::{THING_LOAD, TestModule};
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness, disabled_auth_settings};
use uuid::Uuid;

fn test_module() -> Vec<Box<dyn Module>> {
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
    TestAppBuilder::new(test_module())
        .auth(disabled_auth_settings())
        .plugins()
        .spawn()
        .await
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
