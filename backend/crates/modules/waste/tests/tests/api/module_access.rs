use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    bins::{bin_body, create_bin, id_of, waste_app},
    helpers::{insert_bin, modules},
};
use testkit::{ROOT_ORG_ID, TestApp, auth::spawn_with_auth, seed_user_in_org, set_module};

const KEY: &str = "waste";

const PERMISSIONS: &[&str] = &[
    "waste_bin:create",
    "waste_bin:read",
    "waste_bin:update",
    "waste_bin:delete",
];

struct Fixture {
    app: TestApp,
    harness: testkit::auth::AuthHarness,
    child: Uuid,
    token: String,
    bin: Uuid,
}

async fn child_off() -> Fixture {
    let (harness, app) = spawn_with_auth(modules()).await;
    set_module(&app, ROOT_ORG_ID, KEY, true, true).await;
    let child: Uuid = sqlx::query_scalar(
        "INSERT INTO organizations (id, parent_id, name)
         VALUES (gen_random_uuid(), $1, 'Ohne Abfall') RETURNING id",
    )
    .bind(ROOT_ORG_ID)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    set_module(&app, child, KEY, true, false).await;
    let (_, token) = seed_user_in_org(&harness, &app, ROOT_ORG_ID, "Member", PERMISSIONS).await;
    let bin = insert_bin(&app, "OFF-1", child).await;
    Fixture {
        app,
        harness,
        child,
        token,
        bin,
    }
}

async fn assert_module_disabled(resp: reqwest::Response) {
    assert_eq!(resp.status(), 403);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "module.disabled");
}

impl Fixture {
    fn client(&self) -> reqwest::Client {
        reqwest::Client::new()
    }

    fn url(&self, path: &str) -> String {
        format!("{}/api/v1/waste-bins{path}", self.app.address)
    }

    async fn patch_organization(&self, org: Uuid) -> reqwest::Response {
        self.client()
            .patch(self.url(&format!("/{}/organization", self.bin)))
            .bearer_auth(&self.token)
            .json(&json!({ "organization_id": org }))
            .send()
            .await
            .unwrap()
    }
}

#[tokio::test]
async fn a_bin_where_the_module_is_off_reads_as_not_found() {
    let f = child_off().await;
    let get = f
        .app
        .get_with_bearer(&format!("/api/v1/waste-bins/{}", f.bin), &f.token)
        .await;
    assert_eq!(get.status(), 404);

    let list: Value = f
        .app
        .get_with_bearer("/api/v1/waste-bins", &f.token)
        .await
        .json()
        .await
        .unwrap();
    assert!(list["data"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn writes_to_a_visible_bin_where_the_module_is_off_are_module_disabled() {
    let f = child_off().await;
    let put = f
        .app
        .put_json_with_bearer(
            &format!("/api/v1/waste-bins/{}", f.bin),
            &bin_body("OFF-1"),
            &f.token,
        )
        .await;
    assert_module_disabled(put).await;
    let delete = f
        .app
        .delete_with_bearer(&format!("/api/v1/waste-bins/{}", f.bin), &f.token)
        .await;
    assert_module_disabled(delete).await;
    assert_module_disabled(f.patch_organization(ROOT_ORG_ID).await).await;
}

#[tokio::test]
async fn a_write_without_read_is_not_found() {
    let f = child_off().await;
    let (_, token) = seed_user_in_org(
        &f.harness,
        &f.app,
        f.child,
        "Writer",
        &["waste_bin:update", "waste_bin:delete"],
    )
    .await;
    set_module(&f.app, f.child, KEY, true, true).await;

    let put = f
        .app
        .put_json_with_bearer(
            &format!("/api/v1/waste-bins/{}", f.bin),
            &bin_body("OFF-1"),
            &token,
        )
        .await;
    assert_eq!(put.status(), 404);
    let delete = f
        .app
        .delete_with_bearer(&format!("/api/v1/waste-bins/{}", f.bin), &token)
        .await;
    assert_eq!(delete.status(), 404);
}

#[tokio::test]
async fn a_transfer_needs_the_module_in_the_target() {
    let f = child_off().await;
    let bin = insert_bin(&f.app, "ROOT-1", ROOT_ORG_ID).await;
    let resp = f
        .client()
        .patch(f.url(&format!("/{bin}/organization")))
        .bearer_auth(&f.token)
        .json(&json!({ "organization_id": f.child }))
        .send()
        .await
        .unwrap();
    assert_module_disabled(resp).await;
}

#[tokio::test]
async fn transferring_to_an_unknown_organization_is_not_found() {
    // Login-free app: with login, a target the caller cannot reach answers 403.
    let app = waste_app().await;
    let bin = id_of(&create_bin(&app, "AB-1").await);
    let res = app
        .patch_json(
            &format!("/api/v1/waste-bins/{bin}/organization"),
            &json!({ "organization_id": Uuid::now_v7() }),
        )
        .await;
    assert_eq!(res.status(), 404);
}
