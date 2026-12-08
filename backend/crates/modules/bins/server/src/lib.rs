//! Bins as an inventory module: containers with number, place and size that
//! task modules such as waste collection build on. Its domain types live in
//! `bins-domain`; it knows no task module.

pub mod dashboard;
pub mod error;
pub mod http;
pub mod infra;
pub mod port;
pub mod roles;
pub mod service;
pub mod targets;

use std::sync::Arc;

use bins_domain::{BIN_KIND, port::BinDirectory};
use domain::{
    authorization::ResourceKey,
    module::{ModuleKey, ModuleKind},
};
use include_dir::{Dir, include_dir};
use module_kit::module::{Module, ModuleBuildError, ModuleContext, ModuleRoutes, ModuleRuntime};
use module_kit::seeds::{Seed, SeedSetupError, seeds_from_dir};

use http::state::BinsHttpState;
use infra::{pg_bin::PgBinRepository, statistics::BinStatistics};
use port::BinDirectoryAdapter;
use service::bin_service::BinService;
use targets::BinTargets;

pub use bins_domain::{KEY, key};

pub mod resources {
    use domain::authorization::ResourceKey;

    pub const WASTE_BIN: ResourceKey = bins_domain::WASTE_BIN;
    pub const ALL: [ResourceKey; 1] = [WASTE_BIN];
}

static SEEDS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../seeds");
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../migrations");

pub struct BinsModule;

impl Module for BinsModule {
    fn kind(&self) -> ModuleKind {
        ModuleKind::Inventory
    }

    fn key(&self) -> ModuleKey {
        key()
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn openapi(&self) -> utoipa::openapi::OpenApi {
        module_kit::module::openapi_of(http::protected_routes(), http::TAGS)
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

    fn owned_tables(&self) -> &'static [&'static str] {
        &["bins"]
    }

    fn seeds(&self) -> Result<Vec<Seed>, SeedSetupError> {
        seeds_from_dir(&SEEDS)
    }

    fn build(&self, ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let bins = Arc::new(PgBinRepository::new(ctx.pool.clone()));
        let service = Arc::new(BinService::new(
            bins.clone(),
            bins.clone(),
            bins.clone(),
            ctx.lifecycle.clone(),
        ));
        let state = Arc::new(BinsHttpState {
            bins: service,
            bins_access: ctx.object_access(resources::WASTE_BIN),
            filters: ctx.object_filters(BIN_KIND)?,
        });
        let mut runtime = ModuleRuntime::new(ModuleRoutes {
            public: utoipa_axum::router::OpenApiRouter::new(),
            protected: http::protected_routes().with_state(state),
        });
        runtime.targets = Some(Arc::new(BinTargets::new(bins.clone())));
        runtime.statistics = Some(Arc::new(BinStatistics::new(ctx.pool.clone())));
        runtime.dashboard = Some(Arc::new(dashboard::BinsDashboard::new(ctx.pool.clone())));
        runtime.provide::<dyn BinDirectory>(Arc::new(BinDirectoryAdapter::new(bins)));
        Ok(runtime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_matches_the_constant() {
        assert_eq!(key().as_str(), KEY);
        assert_eq!(BinsModule.key().as_str(), "bins");
    }

    #[test]
    fn bins_is_an_inventory() {
        assert_eq!(BinsModule.kind(), ModuleKind::Inventory);
    }

    #[test]
    fn bins_is_off_by_default() {
        assert!(!BinsModule.default_enabled());
        let profiles = [
            include_str!("../../../../../config/base.yaml"),
            include_str!("../../../../../config/local.yaml"),
            include_str!("../../../../../config/staging.yaml"),
            include_str!("../../../../../config/demo.yaml"),
            include_str!("../../../../../config/production.yaml"),
        ];
        for yaml in profiles {
            let file = config::Config::builder()
                .add_source(config::File::from_str(yaml, config::FileFormat::Yaml))
                .build()
                .unwrap();
            assert!(
                file.get::<config::Value>("modules.bins.default_enabled")
                    .is_err(),
                "no profile may set modules.bins.default_enabled"
            );
        }
    }

    #[test]
    fn migrations_ship_all_files() {
        let names: Vec<_> = BinsModule
            .migrations()
            .iter()
            .map(|m| m.description.to_string())
            .collect();
        assert_eq!(names, ["take over waste bins"]);
    }

    #[test]
    fn resources_are_declared() {
        assert_eq!(
            BinsModule
                .resources()
                .iter()
                .map(|r| r.as_str())
                .collect::<Vec<_>>(),
            ["waste_bin"]
        );
    }

    #[test]
    fn bins_owns_its_table() {
        assert_eq!(BinsModule.owned_tables(), ["bins"]);
    }
}
