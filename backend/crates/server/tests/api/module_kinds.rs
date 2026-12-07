use serde_json::{Value, json};
use uuid::Uuid;

use testkit::{
    ROOT_ORG_ID, TestApp, TestAppBuilder, child_org,
    test_module::{ChoreModule, StockModule},
};

async fn app() -> TestApp {
    let app = TestAppBuilder::new(vec![Box::new(StockModule), Box::new(ChoreModule)])
        .spawn()
        .await;
    app.without_release_fixture().await;
    app
}

async fn release(app: &TestApp, tenant: Uuid, modules: Value) -> reqwest::Response {
    app.put_json(
        &format!("/api/v1/organizations/{tenant}/module-releases"),
        &json!({ "modules": modules }),
    )
    .await
}

async fn switch(app: &TestApp, org: Uuid, modules: Value) -> reqwest::Response {
    app.put_json(
        &format!("/api/v1/organizations/{org}/modules"),
        &json!({ "modules": modules }),
    )
    .await
}

async fn modules_of(app: &TestApp, org: Uuid) -> Value {
    app.get(&format!("/api/v1/organizations/{org}/modules"))
        .await
        .json()
        .await
        .unwrap()
}

fn entry<'a>(list: &'a Value, key: &str) -> Option<&'a Value> {
    list["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["key"] == key)
}

async fn release_cell(app: &TestApp, tenant: Uuid, key: &str) -> Value {
    let body: Value = app
        .get("/api/v1/modules/releases")
        .await
        .json()
        .await
        .unwrap();
    let tenant = body["tenants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["organization_id"] == tenant.to_string())
        .expect("tenant is listed");
    entry(tenant, key).expect("module is listed").clone()
}

async fn tenant_with_both_released(app: &TestApp) -> Uuid {
    let tenant = child_org(app, "Mandant", ROOT_ORG_ID).await;
    let res = release(app, tenant, json!({ "stock": true, "chore": true })).await;
    assert_eq!(res.status(), 200);
    tenant
}

async fn code_of(res: reqwest::Response) -> Value {
    assert_eq!(res.status(), 422);
    res.json::<Value>().await.unwrap()["code"].clone()
}

#[tokio::test]
async fn the_listing_names_kind_and_inventory() {
    let app = app().await;
    let body: Value = app.get("/api/v1/modules").await.json().await.unwrap();
    let modules = body["modules"].as_array().unwrap();
    assert!(modules.contains(&json!({ "key": "chore", "kind": "task", "builds_on": "stock" })));
    assert!(modules.contains(&json!({ "key": "stock", "kind": "inventory", "builds_on": null })));
}

#[tokio::test]
async fn releasing_a_task_releases_and_activates_its_inventory() {
    let app = app().await;
    let tenant = child_org(&app, "Mandant", ROOT_ORG_ID).await;
    assert_eq!(
        release(&app, tenant, json!({ "chore": true }))
            .await
            .status(),
        200
    );

    let list = modules_of(&app, tenant).await;
    let stock = entry(&list, "stock").expect("stock is carried");
    assert_eq!(stock["enabled"], true);
    assert_eq!(stock["own_enabled"], false);
    assert_eq!(stock["required_by"], json!(["chore"]));
    assert_eq!(stock["kind"], "inventory");
    let chore = entry(&list, "chore").unwrap();
    assert_eq!(chore["kind"], "task");
    assert_eq!(chore["builds_on"], "stock");

    let cell = release_cell(&app, tenant, "stock").await;
    assert_eq!(cell["released"], true);
    assert_eq!(cell["own_released"], false);
    assert_eq!(cell["required_by"], json!(["chore"]));
    assert_eq!(cell["enabled"], false);
}

#[tokio::test]
async fn locking_a_required_inventory_answers_422() {
    let app = app().await;
    let tenant = tenant_with_both_released(&app).await;
    let res = release(&app, tenant, json!({ "stock": false })).await;
    assert_eq!(code_of(res).await, "module.required_by");
}

#[tokio::test]
async fn switching_off_a_required_inventory_answers_422() {
    let app = app().await;
    let tenant = tenant_with_both_released(&app).await;
    let res = switch(&app, tenant, json!({ "stock": false })).await;
    assert_eq!(code_of(res).await, "module.required_by");
}

#[tokio::test]
async fn task_and_inventory_off_together_pass() {
    let app = app().await;
    let tenant = tenant_with_both_released(&app).await;
    let res = switch(&app, tenant, json!({ "stock": false, "chore": false })).await;
    assert_eq!(res.status(), 200);
    let list = modules_of(&app, tenant).await;
    assert_eq!(entry(&list, "stock").unwrap()["enabled"], false);
    assert_eq!(entry(&list, "stock").unwrap()["own_enabled"], false);
    assert_eq!(entry(&list, "chore").unwrap()["enabled"], false);
    assert_eq!(entry(&list, "chore").unwrap()["own_enabled"], false);
}

#[tokio::test]
async fn the_own_switch_of_a_carried_inventory_survives_its_task() {
    let app = app().await;
    let tenant = child_org(&app, "Mandant", ROOT_ORG_ID).await;
    assert_eq!(
        release(&app, tenant, json!({ "chore": true }))
            .await
            .status(),
        200
    );

    let res = switch(&app, tenant, json!({ "stock": true })).await;
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();
    assert_eq!(entry(&body, "stock").unwrap()["own_enabled"], true);

    assert_eq!(
        switch(&app, tenant, json!({ "chore": false }))
            .await
            .status(),
        200
    );
    let list = modules_of(&app, tenant).await;
    let stock = entry(&list, "stock").unwrap();
    assert_eq!(stock["enabled"], true);
    assert_eq!(stock["own_enabled"], true);
}

#[tokio::test]
async fn the_ticket_sequence() {
    let app = app().await;
    let tenant = tenant_with_both_released(&app).await;

    assert_eq!(
        release(&app, tenant, json!({ "chore": false }))
            .await
            .status(),
        200
    );
    assert_eq!(
        switch(&app, tenant, json!({ "stock": false }))
            .await
            .status(),
        200
    );
    assert_eq!(
        release(&app, tenant, json!({ "chore": true }))
            .await
            .status(),
        200
    );

    let list = modules_of(&app, tenant).await;
    assert_eq!(entry(&list, "chore").unwrap()["enabled"], true);
    let stock = entry(&list, "stock").unwrap();
    assert_eq!(stock["enabled"], true);
    assert_eq!(stock["own_enabled"], false);

    assert_eq!(
        switch(&app, tenant, json!({ "chore": false }))
            .await
            .status(),
        200
    );
    let list = modules_of(&app, tenant).await;
    assert_eq!(entry(&list, "stock").unwrap()["enabled"], false);
}

#[tokio::test]
async fn the_root_cannot_switch_off_an_inventory_its_active_task_needs() {
    let app = app().await;
    let res = switch(&app, ROOT_ORG_ID, json!({ "stock": true, "chore": true })).await;
    assert_eq!(res.status(), 200);
    let res = switch(&app, ROOT_ORG_ID, json!({ "stock": false })).await;
    assert_eq!(code_of(res).await, "module.required_by");
}

#[tokio::test]
async fn a_sub_organization_sees_the_carried_inventory_active() {
    let app = app().await;
    let tenant = child_org(&app, "Mandant", ROOT_ORG_ID).await;
    let sub = child_org(&app, "Betriebshof", tenant).await;
    assert_eq!(
        release(&app, tenant, json!({ "chore": true }))
            .await
            .status(),
        200
    );

    let body: Value = app.get("/api/v1/modules").await.json().await.unwrap();
    let sub_entry = body["organizations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["organization_id"] == sub.to_string())
        .expect("sub-organization is listed");
    let active = sub_entry["active"].as_array().unwrap();
    assert!(active.contains(&json!("stock")));
    assert!(active.contains(&json!("chore")));
}
