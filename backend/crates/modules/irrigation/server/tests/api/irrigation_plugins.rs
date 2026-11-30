use std::collections::BTreeSet;

use domain::plugin::{PluginDraft, PluginName, PluginSlug, PluginWriter};
use irrigation_domain::plugin_refs::PluginTreeRefs;
use irrigation_server::infra::pg_plugin_tree_refs::PgPluginTreeRefs;
use server::infra::pg_plugin::PgPluginRepository;
use uuid::Uuid;

use crate::helpers::{irrigation_catalog, spawn_app, spawn_app_with_plugins};

const ROOT_ORG: &str = "01980000-0000-7000-8000-000000000001";

fn draft(slug: &str) -> PluginDraft {
    PluginDraft {
        slug: PluginSlug::new(slug).unwrap(),
        name: PluginName::new("Testplugin").unwrap(),
        description: None,
        organization_id: domain::Id::new(Uuid::parse_str(ROOT_ORG).unwrap()),
        permissions: BTreeSet::new(),
        required_permissions: BTreeSet::new(),
        device_capabilities: BTreeSet::new(),
        frontend: domain::plugin::PluginFrontend::None,
    }
}

#[tokio::test]
async fn tree_refs_pages_over_the_keyset() {
    let app = spawn_app().await;
    let repo = PgPluginRepository::new(app.db_pool.clone(), irrigation_catalog());
    let plugin = repo
        .save_new(domain::Id::new_v7(), draft("pager"), None)
        .await
        .unwrap();
    let refs = PgPluginTreeRefs::new(app.db_pool.clone());

    for i in 0..5 {
        let tree_id = insert_tree(&app.db_pool).await;
        refs.link_tree(plugin.id, &format!("ext-{i}"), domain::Id::new(tree_id))
            .await
            .unwrap();
    }

    let first = refs.tree_refs(plugin.id, None, 2).await.unwrap();
    assert_eq!(first.items.len(), 2);
    assert_eq!(first.items[0].external_id, "ext-0");

    let second = refs
        .tree_refs(plugin.id, Some(&first.items[1].external_id), 2)
        .await
        .unwrap();
    assert_eq!(second.items[0].external_id, "ext-2");
}

#[tokio::test]
async fn deleting_a_tree_removes_its_ref() {
    let app = spawn_app().await;
    let repo = PgPluginRepository::new(app.db_pool.clone(), irrigation_catalog());
    let plugin = repo
        .save_new(domain::Id::new_v7(), draft("cascade"), None)
        .await
        .unwrap();
    let refs = PgPluginTreeRefs::new(app.db_pool.clone());
    let tree_id = insert_tree(&app.db_pool).await;
    refs.link_tree(plugin.id, "ext-1", domain::Id::new(tree_id))
        .await
        .unwrap();

    sqlx::query!("DELETE FROM trees WHERE id = $1", tree_id)
        .execute(&app.db_pool)
        .await
        .unwrap();

    assert!(
        refs.tree_ref(plugin.id, "ext-1").await.unwrap().is_none(),
        "the FK must cascade so no ref outlives its tree"
    );
}

async fn insert_tree(pool: &sqlx::PgPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query!(
        r#"INSERT INTO trees (id, number, species, planting_year, latitude, longitude, geometry,
                              watering_status, organization_id)
           VALUES ($1, 'T-1', 'Quercus', 2000, 54.78, 9.43,
                   ST_SetSRID(ST_MakePoint(9.43, 54.78), 4326), 'unknown', $2)"#,
        id,
        Uuid::parse_str(ROOT_ORG).unwrap()
    )
    .execute(pool)
    .await
    .expect("failed to insert tree");
    id
}

#[tokio::test]
async fn unknown_key_is_rejected() {
    let app = spawn_app_with_plugins().await;
    let resp = app
        .post_json_with_bearer(
            "/api/v1/plugins/ingest/trees",
            &serde_json::json!({ "items": [] }),
            "gep_01980000-0000-7000-8000-0000000000c1.deadbeef",
        )
        .await;
    assert_eq!(resp.status().as_u16(), 401);
}

#[tokio::test]
async fn malformed_key_is_rejected() {
    let app = spawn_app_with_plugins().await;
    let resp = app
        .post_json_with_bearer(
            "/api/v1/plugins/ingest/trees",
            &serde_json::json!({ "items": [] }),
            "not-a-plugin-key",
        )
        .await;
    assert_eq!(resp.status().as_u16(), 401);
}

async fn assert_plugins_503(response: reqwest::Response) {
    assert_eq!(response.status().as_u16(), 503);
    let body = response.text().await.unwrap_or_default();
    assert!(
        body.contains("plugins"),
        "expected the error body to mention plugins, got: {body}"
    );
}

#[tokio::test]
async fn ingest_returns_503_when_disabled() {
    let app = spawn_app().await;
    assert_plugins_503(
        app.post_json(
            "/api/v1/plugins/ingest/trees",
            &serde_json::json!({ "items": [] }),
        )
        .await,
    )
    .await;
}
