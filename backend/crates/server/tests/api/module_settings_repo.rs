use std::sync::Arc;

use domain::{Id, module::ModuleKey, organization::Organization, settings::Patch};
use serde_json::{Value, json};
use server::infra::{
    pg_module_settings::PgModuleSettings, pg_organization::PgOrganizationRepository,
};
use uuid::Uuid;

use crate::helpers::spawn_app;
use testkit::{ROOT_ORG_ID, child_org};

fn store(app: &testkit::TestApp) -> PgModuleSettings {
    PgModuleSettings::new(
        app.db_pool.clone(),
        Arc::new(PgOrganizationRepository::new(app.db_pool.clone())),
    )
}

fn module(key: &str) -> ModuleKey {
    ModuleKey::new(key).unwrap()
}

async fn own_values(store: &PgModuleSettings, module: &ModuleKey, org: Uuid) -> Option<Value> {
    store
        .chain(module, Id::<Organization>::new(org))
        .await
        .unwrap()
        .pop()
        .and_then(|level| level.values.get("demand").cloned())
}

async fn history(
    app: &testkit::TestApp,
    org: Uuid,
) -> Vec<(Option<String>, String, Option<Value>)> {
    sqlx::query!(
        r#"SELECT module_key, setting_key AS "key!", new_value
           FROM organization_settings_history
           WHERE organization_id = $1
           ORDER BY changed_at ASC, id ASC"#,
        org
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap()
    .into_iter()
    .map(|r| (r.module_key, r.key, r.new_value))
    .collect()
}

#[tokio::test]
async fn apply_then_chain_round_trips() {
    let app = spawn_app().await;
    let org = child_org(&app, "Speicher", ROOT_ORG_ID).await;
    let store = store(&app);
    let alpha = module("alpha");

    store
        .apply(
            &alpha,
            Id::new(org),
            &[("demand", Patch::Set(json!(120.0)))],
            None,
        )
        .await
        .unwrap();

    let chain = store.chain(&alpha, Id::new(org)).await.unwrap();
    assert_eq!(chain.first().unwrap().organization_id, Id::new(ROOT_ORG_ID));
    assert_eq!(own_values(&store, &alpha, org).await, Some(json!(120.0)));
}

#[tokio::test]
async fn clear_deletes_the_row() {
    let app = spawn_app().await;
    let org = child_org(&app, "Leeren", ROOT_ORG_ID).await;
    let store = store(&app);
    let alpha = module("alpha");

    store
        .apply(
            &alpha,
            Id::new(org),
            &[("demand", Patch::Set(json!(120.0)))],
            None,
        )
        .await
        .unwrap();
    store
        .apply(&alpha, Id::new(org), &[("demand", Patch::Clear)], None)
        .await
        .unwrap();

    let rows = sqlx::query_scalar!(
        "SELECT count(*) FROM module_settings WHERE organization_id = $1",
        org
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();
    assert_eq!(rows, Some(0));
}

#[tokio::test]
async fn values_of_another_module_stay_apart() {
    let app = spawn_app().await;
    let org = child_org(&app, "Getrennt", ROOT_ORG_ID).await;
    let store = store(&app);
    let (alpha, beta) = (module("alpha"), module("beta"));

    store
        .apply(
            &alpha,
            Id::new(org),
            &[("demand", Patch::Set(json!(1.0)))],
            None,
        )
        .await
        .unwrap();
    store
        .apply(
            &beta,
            Id::new(org),
            &[("demand", Patch::Set(json!(2.0)))],
            None,
        )
        .await
        .unwrap();

    assert_eq!(own_values(&store, &alpha, org).await, Some(json!(1.0)));
    assert_eq!(own_values(&store, &beta, org).await, Some(json!(2.0)));
}

#[tokio::test]
async fn each_change_writes_one_history_row_with_the_module_key() {
    let app = spawn_app().await;
    let org = child_org(&app, "Verlauf", ROOT_ORG_ID).await;
    let store = store(&app);
    let alpha = module("alpha");

    for value in [json!(10.0), json!(20.0), json!(20.0)] {
        store
            .apply(&alpha, Id::new(org), &[("demand", Patch::Set(value))], None)
            .await
            .unwrap();
    }

    assert_eq!(
        history(&app, org).await,
        vec![
            (
                Some("alpha".to_string()),
                "demand".to_string(),
                Some(json!(10.0))
            ),
            (
                Some("alpha".to_string()),
                "demand".to_string(),
                Some(json!(20.0))
            ),
        ]
    );
}

#[tokio::test]
async fn an_unknown_organization_is_not_found() {
    let app = spawn_app().await;
    let result = store(&app)
        .chain(&module("alpha"), Id::new(Uuid::now_v7()))
        .await;
    assert!(matches!(result, Err(domain::RepositoryError::NotFound)));
}
