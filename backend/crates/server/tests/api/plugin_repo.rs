use domain::plugin::{PluginDraft, PluginName, PluginReader, PluginSlug, PluginWriter};
use server::infra::pg_plugin::PgPluginRepository;
use std::collections::BTreeSet;
use uuid::Uuid;

use crate::helpers::{spawn_app, test_module_catalog};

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
async fn save_new_then_load_by_slug() {
    let app = spawn_app().await;
    let repo = PgPluginRepository::new(app.db_pool.clone(), test_module_catalog());

    let id = domain::Id::new_v7();
    let saved = repo.save_new(id, draft("acme"), None).await.unwrap();
    let loaded = repo
        .by_slug(&PluginSlug::new("acme").unwrap())
        .await
        .unwrap();

    assert_eq!(loaded.id, saved.id);
    assert!(!loaded.enabled(), "a new plugin starts disabled");
    assert!(loaded.key_hash().is_none());
}
