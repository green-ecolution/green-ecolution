//! Waste as a module. Its domain types live in `waste-domain`; the services,
//! adapters and routes here reach the core only through its public types and
//! the `ModuleContext`.

pub mod dashboard;
pub mod error;
pub mod handlers;
pub mod http;
pub mod infra;
pub mod planning;
pub mod roles;
pub mod sensor_parser;
pub mod service;
pub mod settings;
pub mod targets;

use std::sync::Arc;

use domain::{
    authorization::ResourceKey, capacity::CapacityKindSpec, module::ModuleKey,
    sensor_model::AbilitySpec,
};
use include_dir::{Dir, include_dir};
use module_kit::module::{Module, ModuleBuildError, ModuleContext, ModuleRoutes, ModuleRuntime};
use module_kit::seeds::{Seed, SeedSetupError, seeds_from_dir};
use waste_domain::settings::FullThreshold;

use http::state::WasteHttpState;
use infra::pg_waste_bin::PgWasteBinRepository;
use sensor_parser::DistanceSensorParser;
use service::{fill_rules::FillRulesResolver, waste_bin_service::WasteBinService};
use targets::WasteTargets;

pub use waste_domain::{KEY, key};

/// The `modules.waste` section of the YAML.
#[derive(serde::Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WasteConfig {
    #[serde(default = "default_full_threshold_percent")]
    pub full_threshold_percent: u8,
}

fn default_full_threshold_percent() -> u8 {
    FullThreshold::DEFAULT
}

pub mod resources {
    use domain::authorization::ResourceKey;

    pub const WASTE_BIN: ResourceKey = ResourceKey::declare("waste_bin");
    pub const COLLECTION_PLAN: ResourceKey = ResourceKey::declare("collection_plan");
    pub const ALL: [ResourceKey; 2] = [WASTE_BIN, COLLECTION_PLAN];
}

static SEEDS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../seeds");
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../migrations");

pub struct WasteModule;

impl Module for WasteModule {
    fn kind(&self) -> domain::module::ModuleKind {
        domain::module::ModuleKind::Task { builds_on: None }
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

    fn capacity_kinds(&self) -> Vec<CapacityKindSpec> {
        vec![waste_domain::capacity_kind_spec()]
    }

    fn sensor_abilities(&self) -> Vec<AbilitySpec> {
        waste_domain::sensor::abilities()
    }

    fn migrations(&self) -> Vec<sqlx::migrate::Migration> {
        MIGRATOR.iter().cloned().collect()
    }

    fn owned_tables(&self) -> &'static [&'static str] {
        &["waste_bins"]
    }

    fn seeds(&self) -> Result<Vec<Seed>, SeedSetupError> {
        seeds_from_dir(&SEEDS)
    }

    fn settings(
        &self,
        config: &module_kit::config::ModuleConfig,
    ) -> Result<module_kit::settings::SettingsDeclaration, ModuleBuildError> {
        let config: WasteConfig = config.parse()?;
        settings::declaration(&config).map_err(|e| ModuleBuildError {
            module: key(),
            reason: e.to_string(),
        })
    }

    fn build(&self, ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let bins = Arc::new(PgWasteBinRepository::new(ctx.pool.clone()));
        let fill_rules = Arc::new(FillRulesResolver::new(
            ctx.settings.clone(),
            ctx.own_settings.clone(),
        ));
        let bin_service = Arc::new(WasteBinService::new(
            bins.clone(),
            bins.clone(),
            ctx.plans.clone(),
            ctx.targets.clone(),
            fill_rules.clone(),
            ctx.organizations.clone(),
        ));
        let state = Arc::new(WasteHttpState {
            bins: bin_service.clone(),
            bins_access: ctx.object_access(resources::WASTE_BIN),
        });
        let mut runtime = ModuleRuntime::new(ModuleRoutes {
            public: utoipa_axum::router::OpenApiRouter::new(),
            protected: http::protected_routes().with_state(state),
        });
        runtime.targets = Some(Arc::new(WasteTargets::new(bins.clone())));
        runtime.sensor_parsers = vec![Arc::new(DistanceSensorParser)];
        runtime.planning = Some(Arc::new(planning::WastePlanning::new(
            bins.clone(),
            ctx.organizations.clone(),
            fill_rules,
        )));
        runtime.statistics = Some(Arc::new(infra::statistics::WasteStatistics::new(
            ctx.pool.clone(),
        )));
        runtime.dashboard = Some(Arc::new(dashboard::WasteDashboard::new(
            bin_service,
            ctx.pool.clone(),
        )));
        runtime.event_handlers = handlers::all(bins.clone(), bins);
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
    fn string_values_from_env_overrides_fill_the_numeric_field() {
        let config: WasteConfig = config_with(&[("modules.waste.full_threshold_percent", "90")])
            .deserialize()
            .unwrap();
        assert_eq!(config.full_threshold_percent, 90);
    }

    #[test]
    fn an_absent_section_yields_the_defaults() {
        let config: WasteConfig = config_with(&[]).deserialize().unwrap();
        assert_eq!(config.full_threshold_percent, 80);
    }

    #[test]
    fn the_config_section_meets_the_contract() {
        check_contract::<WasteConfig>(
            &key(),
            ("full_treshold_percent", "90"),
            include_str!("../../../../../config/base.yaml"),
        );
    }

    #[test]
    fn key_matches_the_constant() {
        assert_eq!(key().as_str(), KEY);
    }

    #[test]
    fn waste_is_off_by_default() {
        assert!(!WasteModule.default_enabled());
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
                file.get::<config::Value>("modules.waste.default_enabled")
                    .is_err(),
                "no profile may set modules.waste.default_enabled"
            );
        }
    }

    #[test]
    fn migrations_ship_all_files() {
        let names: Vec<_> = WasteModule
            .migrations()
            .iter()
            .map(|m| m.description.to_string())
            .collect();
        assert_eq!(
            names,
            [
                "create waste bins",
                "create waste settings",
                "add distance sensor model",
                "add waste role templates",
                "move waste settings"
            ]
        );
    }

    #[test]
    fn resources_are_declared() {
        assert_eq!(
            WasteModule
                .resources()
                .iter()
                .map(|r| r.as_str())
                .collect::<Vec<_>>(),
            ["waste_bin", "collection_plan"]
        );
    }
}
