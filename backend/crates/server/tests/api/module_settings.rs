use std::sync::Arc;

use domain::Id;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::helpers::spawn_active;
use testkit::{
    ROOT_ORG_ID, TestApp, TestAppBuilder, child_org, seed_user_with_permissions, set_module,
    test_module::{KEY, Probe, TTL, TestModule},
};

fn url(org: impl std::fmt::Display) -> String {
    format!("/api/v1/organizations/{org}/settings/{KEY}")
}

async fn settings_of(app: &TestApp, org: Uuid) -> Value {
    let resp = app.get(&url(org)).await;
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

async fn put(app: &TestApp, org: Uuid, body: Value) -> reqwest::Response {
    app.put_json(&url(org), &body).await
}

async fn stored_rows(app: &TestApp, org: Uuid) -> i64 {
    sqlx::query_scalar!(
        "SELECT count(*) FROM module_settings WHERE organization_id = $1",
        org
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap()
    .unwrap_or_default()
}

#[tokio::test]
async fn get_returns_value_inherited_value_and_unit_per_field() {
    let app = spawn_active().await;

    assert_eq!(
        settings_of(&app, ROOT_ORG_ID).await,
        json!({
            "demand": { "value": 80.0, "inherited_value": 80.0, "unit": "l" },
            "ttl_secs": { "value": 86_400, "inherited_value": 86_400, "unit": "s" },
        })
    );
}

#[tokio::test]
async fn put_stores_an_own_value_and_children_inherit_it() {
    let app = spawn_active().await;
    let tenant = child_org(&app, "Mandant", ROOT_ORG_ID).await;
    let child = child_org(&app, "Kind", tenant).await;

    let resp = put(&app, tenant, json!({ "demand": 120 })).await;
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["demand"]["value"], 120.0);

    let at_tenant = settings_of(&app, tenant).await;
    assert_eq!(at_tenant["demand"]["value"], 120.0);
    assert_eq!(at_tenant["demand"]["inherited_value"], 80.0);
    let below = settings_of(&app, child).await;
    assert_eq!(below["demand"]["value"], 120.0);
    assert_eq!(below["demand"]["inherited_value"], 120.0);
}

#[tokio::test]
async fn sending_the_inherited_value_drops_the_own_one() {
    let app = spawn_active().await;
    let tenant = child_org(&app, "Zurück", ROOT_ORG_ID).await;

    put(&app, tenant, json!({ "demand": 120 })).await;
    let resp = put(&app, tenant, json!({ "demand": 80 })).await;
    assert_eq!(resp.status(), 200);

    assert_eq!(stored_rows(&app, tenant).await, 0);
    let last = sqlx::query!(
        r#"SELECT module_key, previous_value, new_value FROM organization_settings_history
           WHERE organization_id = $1
           ORDER BY changed_at DESC, id DESC LIMIT 1"#,
        tenant
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(last.module_key.as_deref(), Some(KEY));
    assert_eq!(last.previous_value, Some(json!(120.0)));
    assert_eq!(last.new_value, None);
}

#[tokio::test]
async fn resubmitting_a_migrated_whole_number_writes_no_history() {
    let app = spawn_active().await;
    let tenant = child_org(&app, "Migriert", ROOT_ORG_ID).await;
    // The data migration stores whole liters through to_jsonb(float8), which yields 55, not 55.0.
    sqlx::query(
        "INSERT INTO module_settings (organization_id, module_key, key, value)
         VALUES ($1, $2, 'demand', '55'::jsonb)",
    )
    .bind(tenant)
    .bind(KEY)
    .execute(&app.db_pool)
    .await
    .unwrap();

    let resp = put(&app, tenant, json!({ "demand": 55.0 })).await;
    assert_eq!(resp.status(), 200);

    let history: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM organization_settings_history WHERE organization_id = $1",
    )
    .bind(tenant)
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(history, 0);
}

#[tokio::test]
async fn null_counts_as_omitted() {
    let app = spawn_active().await;
    let tenant = child_org(&app, "Null", ROOT_ORG_ID).await;

    put(&app, tenant, json!({ "demand": 120 })).await;
    let resp = put(&app, tenant, json!({ "demand": null, "ttl_secs": 7_200 })).await;
    assert_eq!(resp.status(), 200);

    let body = settings_of(&app, tenant).await;
    assert_eq!(body["demand"]["value"], 120.0);
    assert_eq!(body["ttl_secs"]["value"], 7_200);
}

#[tokio::test]
async fn out_of_range_and_wrong_type_answer_400() {
    let app = spawn_active().await;
    let tenant = child_org(&app, "Falsch", ROOT_ORG_ID).await;

    for body in [
        json!({ "demand": 0 }),
        json!({ "demand": "80" }),
        json!({ "ttl_secs": 3_600.5 }),
        json!({ "nope": 1 }),
    ] {
        let resp = put(&app, tenant, body.clone()).await;
        assert_eq!(resp.status(), 400, "{body}");
        let error: Value = resp.json().await.unwrap();
        assert_eq!(error["code"], "request.validation_failed", "{body}");
    }
    assert_eq!(stored_rows(&app, tenant).await, 0);
}

#[tokio::test]
async fn an_unknown_module_answers_404() {
    let app = spawn_active().await;

    let get = app
        .get(&format!(
            "/api/v1/organizations/{ROOT_ORG_ID}/settings/nope"
        ))
        .await;
    assert_eq!(get.status(), 404);
    let put = app
        .put_json(
            &format!("/api/v1/organizations/{ROOT_ORG_ID}/settings/nope"),
            &json!({}),
        )
        .await;
    assert_eq!(put.status(), 404);
}

#[tokio::test]
async fn an_unknown_organization_answers_404() {
    let app = spawn_active().await;
    assert_eq!(app.get(&url(Uuid::now_v7())).await.status(), 404);
}

#[tokio::test]
async fn read_needs_setting_read_and_write_needs_setting_update() {
    let harness = testkit::auth::AuthHarness::start().await;
    let app = TestAppBuilder::new(vec![Box::new(
        TestModule::new(Default::default()).switched_on(),
    )])
    .auth(harness.auth_settings(true))
    .spawn()
    .await;
    let (none, no_rights) =
        seed_user_with_permissions(&harness, &app, "Ohne", &["organization:read"]).await;
    let (reader, read_only) =
        seed_user_with_permissions(&harness, &app, "Leser", &["setting:read"]).await;
    let (writer, read_write) = seed_user_with_permissions(
        &harness,
        &app,
        "Schreiber",
        &["setting:read", "setting:update"],
    )
    .await;
    for org in [none, reader, writer] {
        set_module(&app, org, KEY, true, true).await;
    }

    assert_eq!(
        app.get_with_bearer(&url(none), &no_rights).await.status(),
        403
    );
    assert_eq!(
        app.get_with_bearer(&url(reader), &read_only).await.status(),
        200
    );
    let refused = app
        .put_json_with_bearer(&url(reader), &json!({ "demand": 120 }), &read_only)
        .await;
    assert_eq!(refused.status(), 403);
    let accepted = app
        .put_json_with_bearer(&url(writer), &json!({ "demand": 120 }), &read_write)
        .await;
    assert_eq!(accepted.status(), 200);
}

#[tokio::test]
async fn writing_while_the_module_is_off_answers_module_disabled() {
    let app = spawn_active().await;
    let tenant = child_org(&app, "Aus", ROOT_ORG_ID).await;
    set_module(&app, tenant, KEY, true, false).await;

    let resp = put(&app, tenant, json!({ "demand": 120 })).await;
    assert_eq!(resp.status(), 403);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["code"], "module.disabled");
    assert_eq!(app.get(&url(tenant)).await.status(), 200);
}

#[tokio::test]
async fn the_module_reads_its_values_typed() {
    let probe = Arc::new(Probe::default());
    let app = TestAppBuilder::new(vec![Box::new(TestModule::new(probe.clone()).switched_on())])
        .spawn()
        .await;
    let tenant = child_org(&app, "Typisiert", ROOT_ORG_ID).await;
    put(&app, tenant, json!({ "ttl_secs": 7_200 })).await;

    let reader = probe.settings.get().expect("the module was built");
    let resolved = reader.resolve(Id::new(tenant)).await.unwrap();
    assert_eq!(resolved.get(&TTL).unwrap(), 7_200);
}
