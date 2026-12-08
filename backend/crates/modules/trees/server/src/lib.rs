//! Trees as an inventory module: street and park trees with number, species,
//! planting year and position that task modules such as irrigation build on.
//! Its domain types live in `trees-domain`; it knows no task module.

pub mod dashboard;
pub mod error;
pub mod http;
pub mod infra;
pub mod plugin_refs;
pub mod port;
pub mod roles;
pub mod service;
pub mod targets;

use std::sync::Arc;

use domain::{
    authorization::ResourceKey,
    module::{ModuleKey, ModuleKind},
};
use include_dir::{Dir, include_dir};
use module_kit::module::{Module, ModuleBuildError, ModuleContext, ModuleRoutes, ModuleRuntime};
use module_kit::seeds::{Seed, SeedSetupError, seeds_from_dir};
use trees_domain::{
    TREE_KIND,
    port::{TreeCommands, TreeDirectory},
};

use http::state::{NearestTreeLimits, TreesHttpState};
use infra::{
    pg_plugin_tree_refs::PgPluginTreeRefs, pg_tree::PgTreeRepository, statistics::TreeStatistics,
};
use port::{TreeCommandsAdapter, TreeDirectoryAdapter};
use service::{plugin_ingest_service::PluginIngestService, tree_service::TreeService};
use targets::TreeTargets;

pub use trees_domain::{KEY, key};

/// The `modules.trees` section of the YAML.
#[derive(serde::Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TreesConfig {
    #[serde(default = "default_nearest_max_radius")]
    pub nearest_max_radius: f64,
    #[serde(default = "default_nearest_default_limit")]
    pub nearest_default_limit: u32,
    #[serde(default = "default_nearest_max_limit")]
    pub nearest_max_limit: u32,
}

fn default_nearest_max_radius() -> f64 {
    500.0
}
fn default_nearest_default_limit() -> u32 {
    10
}
fn default_nearest_max_limit() -> u32 {
    50
}

pub mod resources {
    use domain::authorization::ResourceKey;

    pub const TREE: ResourceKey = trees_domain::TREE;
    pub const ALL: [ResourceKey; 1] = [TREE];
}

#[cfg(test)]
pub(crate) fn test_catalog() -> domain::authorization::ResourceCatalog {
    domain::authorization::ResourceCatalog::new(resources::ALL).unwrap()
}

static SEEDS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../seeds");
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../migrations");

pub struct TreesModule;

impl Module for TreesModule {
    fn kind(&self) -> ModuleKind {
        ModuleKind::Inventory
    }

    fn key(&self) -> ModuleKey {
        key()
    }

    fn default_enabled(&self) -> bool {
        true
    }

    fn openapi(&self) -> utoipa::openapi::OpenApi {
        module_kit::module::openapi_of(
            http::public_routes().merge(http::protected_routes()),
            http::TAGS,
        )
    }

    fn resources(&self) -> &'static [ResourceKey] {
        &resources::ALL
    }

    fn role_templates(&self) -> domain::role::RoleTemplateDeclaration {
        roles::declaration()
    }

    fn migrations(&self) -> Vec<sqlx::migrate::Migration> {
        MIGRATOR.iter().cloned().collect()
    }

    // The core migrations still create these; only this module queries them.
    fn owned_tables(&self) -> &'static [&'static str] {
        &["trees", "plugin_tree_refs"]
    }

    fn seeds(&self) -> Result<Vec<Seed>, SeedSetupError> {
        seeds_from_dir(&SEEDS)
    }

    fn build(&self, ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let config: TreesConfig = ctx.module_config()?;
        let trees = Arc::new(PgTreeRepository::new(ctx.pool.clone()));
        let service = Arc::new(TreeService::new(
            trees.clone(),
            trees.clone(),
            trees.clone(),
            ctx.lifecycle.clone(),
            ctx.event_bus.clone(),
        ));
        let plugin_ingest = Arc::new(PluginIngestService::new(
            trees.clone(),
            trees.clone(),
            Arc::new(PgPluginTreeRefs::new(ctx.pool.clone())),
            service.clone(),
            ctx.event_bus.clone(),
            ctx.authorization.clone(),
            ctx.access.clone(),
        ));
        let state = Arc::new(TreesHttpState {
            trees: service.clone(),
            plugin_ingest,
            sensors: ctx.sensors.clone(),
            trees_access: ctx.object_access(resources::TREE),
            filters: ctx.object_filters(TREE_KIND)?,
            sorts: ctx.object_sorts(TREE_KIND)?,
            plugin_auth: ctx.plugin_auth.clone(),
            nearest_limits: NearestTreeLimits {
                max_radius_meters: config.nearest_max_radius,
                default_limit: config.nearest_default_limit,
                max_limit: config.nearest_max_limit,
            },
        });
        let mut runtime = ModuleRuntime::new(ModuleRoutes {
            public: http::public_routes().with_state(state.clone()),
            protected: http::protected_routes().with_state(state),
        });
        runtime.targets = Some(Arc::new(TreeTargets::new(trees.clone())));
        runtime.statistics = Some(Arc::new(TreeStatistics::new(ctx.pool.clone())));
        runtime.dashboard = Some(Arc::new(dashboard::TreesDashboard::new(ctx.pool.clone())));
        runtime.provide::<dyn TreeDirectory>(Arc::new(TreeDirectoryAdapter::new(trees)));
        runtime.provide_for::<dyn TreeCommands>(move |task| {
            Arc::new(TreeCommandsAdapter::new(service.clone(), task.clone()))
        });
        Ok(runtime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use module_kit::config::{
        ModuleConfig,
        testing::{check_contract, section},
    };

    fn config_with(overrides: &[(&str, &str)]) -> ModuleConfig {
        section(&key(), overrides)
    }

    #[test]
    fn key_matches_the_constant() {
        assert_eq!(key().as_str(), KEY);
        assert_eq!(TreesModule.key().as_str(), "trees");
    }

    #[test]
    fn trees_is_an_inventory() {
        assert_eq!(TreesModule.kind(), ModuleKind::Inventory);
    }

    #[test]
    fn trees_is_on_by_default() {
        assert!(TreesModule.default_enabled());
    }

    #[test]
    fn migrations_ship_all_files() {
        let names: Vec<_> = TreesModule
            .migrations()
            .iter()
            .map(|m| m.description.to_string())
            .collect();
        assert_eq!(names, ["take over trees"]);
    }

    #[test]
    fn resources_are_declared() {
        assert_eq!(
            TreesModule
                .resources()
                .iter()
                .map(|r| r.as_str())
                .collect::<Vec<_>>(),
            ["tree"]
        );
    }

    #[test]
    fn trees_owns_its_tables() {
        assert_eq!(TreesModule.owned_tables(), ["trees", "plugin_tree_refs"]);
    }

    #[test]
    fn string_values_from_env_overrides_fill_the_numeric_fields() {
        let config: TreesConfig = config_with(&[("modules.trees.nearest_default_limit", "7")])
            .deserialize()
            .unwrap();
        assert_eq!(config.nearest_default_limit, 7);
        assert_eq!(config.nearest_max_limit, 50);
        assert_eq!(config.nearest_max_radius, 500.0);
    }

    #[test]
    fn the_config_section_meets_the_contract() {
        check_contract::<TreesConfig>(
            &key(),
            ("nearest_radius", "90"),
            include_str!("../../../../../config/base.yaml"),
        );
    }
}
