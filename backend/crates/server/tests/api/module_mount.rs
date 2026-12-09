use serde_json::{Value, json};
use uuid::Uuid;

use testkit::{
    ROOT_ORG_ID, TestApp, TestAppBuilder, child_org, set_module,
    test_module::{ChoreModule, StockModule},
};

const BBOX: &str = "54.0,9.0,55.0,10.0";

fn modules() -> Vec<Box<dyn module_kit::module::Module>> {
    vec![Box::new(StockModule), Box::new(ChoreModule)]
}

async fn app() -> TestApp {
    TestAppBuilder::new(modules()).spawn().await
}

async fn item(app: &TestApp) -> Uuid {
    let org = child_org(app, "Lager", ROOT_ORG_ID).await;
    set_module(app, org, "stock", true, true).await;
    let res = app
        .post_json(
            "/api/v1/stock",
            &json!({ "organization_id": org, "number": "A-1" }),
        )
        .await;
    assert_eq!(res.status(), 201, "{}", res.text().await.unwrap());
    let body: Value = res.json().await.unwrap();
    Uuid::parse_str(body["id"].as_str().unwrap()).unwrap()
}

#[tokio::test]
async fn a_module_root_is_served_under_its_key() {
    let app = app().await;
    let id = item(&app).await;

    let list = app.get("/api/v1/stock").await;
    assert_eq!(list.status(), 200, "{}", list.text().await.unwrap());
    let one = app.get(&format!("/api/v1/stock/{id}")).await;
    assert_eq!(one.status(), 200, "{}", one.text().await.unwrap());
    let body: Value = one.json().await.unwrap();
    assert_eq!(body["number"], "A-1");
}

#[tokio::test]
async fn a_module_root_with_a_trailing_slash_is_no_route() {
    let app = app().await;

    let res = app.get("/api/v1/stock/").await;
    assert_eq!(res.status(), 404);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["code"], "request.unknown_endpoint");
}

#[tokio::test]
async fn module_paths_are_relative_to_the_key() {
    let app = app().await;

    let bare = app.get(&format!("/api/v1/items/states?bbox={BBOX}")).await;
    assert_eq!(bare.status(), 404);
    let body: Value = bare.json().await.unwrap();
    assert_eq!(body["code"], "request.unknown_endpoint");

    let keyed = app
        .get(&format!("/api/v1/chore/items/states?bbox={BBOX}"))
        .await;
    assert_eq!(keyed.status(), 200, "{}", keyed.text().await.unwrap());
}

#[tokio::test]
async fn the_served_spec_documents_module_paths_under_the_key() {
    let app = app().await;
    let spec: Value = app
        .get("/api-docs/openapi.json")
        .await
        .json()
        .await
        .unwrap();
    let paths: Vec<&str> = spec["paths"]
        .as_object()
        .expect("paths is an object")
        .keys()
        .map(String::as_str)
        .collect();

    for expected in ["/v1/stock", "/v1/stock/{id}", "/v1/chore/crews"] {
        assert!(paths.contains(&expected), "{expected} missing: {paths:?}");
    }
    assert!(
        paths.iter().all(|path| !path.ends_with('/')),
        "no path ends with a slash: {paths:?}"
    );
}

#[tokio::test]
async fn a_public_module_route_needs_no_token_and_a_protected_one_does() {
    let (_harness, app) = testkit::auth::spawn_with_auth(modules()).await;

    let public = app.get("/api/v1/stock/kinds").await;
    assert_eq!(public.status(), 200, "{}", public.text().await.unwrap());
    let protected = app.get("/api/v1/stock").await;
    assert_eq!(protected.status(), 401);
}
