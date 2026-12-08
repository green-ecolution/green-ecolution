//! Irrigation as a task module on the trees inventory: clusters, the watering
//! state of trees and the watering tours. Its domain types live in
//! `irrigation-domain`; the services, adapters and routes below reach the core
//! only through its public types and the `ModuleContext`, and the trees only
//! through `trees-domain`.

pub mod error;
pub mod filter;
pub mod handlers;
pub mod http;
pub mod infra;
pub mod participant;
pub mod planning;
pub mod roles;
pub mod sensor_parsers;
pub mod service;
pub mod settings;
pub mod sort;
mod states;
pub mod targets;

use std::{sync::Arc, time::Duration};

use domain::{
    authorization::ResourceKey, capacity::CapacityKindSpec, module::ModuleKey,
    sensor_model::AbilitySpec, target::TargetKind,
};
use include_dir::{Dir, include_dir};
use module_kit::lifecycle::ObjectKindRef;
use module_kit::module::{Module, ModuleBuildError, ModuleContext, ModuleRoutes, ModuleRuntime};
use module_kit::seeds::{Seed, SeedSetupError, seeds_from_dir};
use trees_domain::port::{TreeCommands, TreeDirectory};

use http::state::IrrigationHttpState;
use infra::{
    pg_cluster::PgTreeClusterRepository, pg_evaluation::PgEvaluationRepository,
    pg_tree_state::PgTreeStateRepository,
};
use participant::TreeMembership;
use service::{
    cluster_service::{ClusterService, TreeAccess},
    evaluation_service::EvaluationService,
    sensor_overview::IrrigationSensorService,
};

pub use irrigation_domain::{KEY, key};

/// The `modules.irrigation` section of the YAML.
#[derive(serde::Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IrrigationConfig {
    #[serde(default = "default_tree_demand_liters")]
    pub tree_demand_liters: f64,
    #[serde(default = "default_just_watered_ttl_secs")]
    pub just_watered_ttl_secs: u64,
    #[serde(default = "default_just_watered_sweep_interval_secs")]
    pub just_watered_sweep_interval_secs: u64,
}

fn default_tree_demand_liters() -> f64 {
    80.0
}
fn default_just_watered_ttl_secs() -> u64 {
    86_400
}
fn default_just_watered_sweep_interval_secs() -> u64 {
    3_600
}

pub mod resources {
    use domain::authorization::ResourceKey;

    pub const TREE_CLUSTER: ResourceKey = ResourceKey::declare("tree_cluster");
    pub const WATERING_PLAN: ResourceKey = ResourceKey::declare("watering_plan");
    pub const ALL: [ResourceKey; 2] = [TREE_CLUSTER, WATERING_PLAN];
}

static SEEDS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../seeds");
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../migrations");

pub struct IrrigationModule;

impl Module for IrrigationModule {
    fn kind(&self) -> domain::module::ModuleKind {
        domain::module::ModuleKind::Task {
            builds_on: Some(trees_domain::key()),
        }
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

    // The core migrations still create `tree_clusters`; only this module queries it.
    fn owned_tables(&self) -> &'static [&'static str] {
        &["tree_clusters", "irrigation_tree_states"]
    }

    fn capacity_kinds(&self) -> Vec<CapacityKindSpec> {
        vec![irrigation_domain::capacity_kind_spec()]
    }

    fn sensor_abilities(&self) -> Vec<AbilitySpec> {
        irrigation_domain::sensor::abilities()
    }

    fn seeds(&self) -> Result<Vec<Seed>, SeedSetupError> {
        seeds_from_dir(&SEEDS)
    }

    fn settings(
        &self,
        config: &module_kit::config::ModuleConfig,
    ) -> Result<module_kit::settings::SettingsDeclaration, ModuleBuildError> {
        let config: IrrigationConfig = config.parse()?;
        settings::declaration(&config).map_err(|e| ModuleBuildError {
            module: key(),
            reason: e.to_string(),
        })
    }

    fn build(&self, ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
        let config: IrrigationConfig = ctx.module_config()?;
        let settings = ctx.own_settings.clone();
        let directory = ctx.port::<dyn TreeDirectory>()?;
        let commands = ctx.port::<dyn TreeCommands>()?;
        let states = Arc::new(PgTreeStateRepository::new(ctx.pool.clone()));
        let clusters = Arc::new(PgTreeClusterRepository::new(
            ctx.pool.clone(),
            ctx.sensor_readings.clone(),
        ));

        let cluster_service = Arc::new(ClusterService::new(
            clusters.clone(),
            clusters.clone(),
            TreeAccess {
                directory: directory.clone(),
                commands,
                states: states.clone(),
                state_writer: states.clone(),
                sensors: states.clone(),
            },
            ctx.event_bus.clone(),
            ctx.targets.clone(),
            ctx.plans.clone(),
        ));

        let state = Arc::new(IrrigationHttpState {
            cluster_trees: states.clone(),
            tree_states: states.clone(),
            clusters: cluster_service.clone(),
            evaluation: Arc::new(EvaluationService::new(Arc::new(
                PgEvaluationRepository::new(ctx.pool.clone()),
            ))),
            sensor_overview: Arc::new(IrrigationSensorService::new(
                ctx.sensors.clone(),
                states.clone(),
                clusters.clone(),
            )),
            sensors: ctx.sensors.clone(),
            plans: ctx.plans.clone(),
            regions: ctx.regions.clone(),
            trees_access: ctx.object_access(trees_domain::TREE),
            clusters_access: ctx.object_access(resources::TREE_CLUSTER),
            sensors_access: ctx.object_access(ResourceKey::SENSOR),
            plans_access: ctx.object_access(resources::WATERING_PLAN),
            vehicles_access: ctx.object_access(ResourceKey::VEHICLE),
        });
        let mut runtime = ModuleRuntime::new(ModuleRoutes {
            public: http::public_routes().with_state(state.clone()),
            protected: http::protected_routes().with_state(state),
        });
        runtime.event_handlers = handlers::all(handlers::Deps {
            trees: directory,
            states: states.clone(),
            state_writer: states.clone(),
            sensors: states.clone(),
            clusters: clusters.clone(),
            cluster_writer: clusters.clone(),
            regions: ctx.regions.clone(),
            readings: ctx.sensor_readings.clone(),
        });
        let tree_kind = TargetKind::new(trees_domain::TREE_KIND).map_err(|e| ModuleBuildError {
            module: key(),
            reason: e.to_string(),
        })?;
        let trees = ObjectKindRef {
            module: trees_domain::key(),
            kind: tree_kind,
        };
        runtime
            .filters
            .push((trees.clone(), Arc::new(filter::WateringStatusFilter)));
        runtime
            .filters
            .push((trees.clone(), Arc::new(filter::ClusterFilter)));
        runtime
            .sorts
            .push((trees.clone(), Arc::new(sort::WateringStatusSort)));
        runtime
            .sorts
            .push((trees.clone(), Arc::new(sort::LastWateredSort)));
        runtime
            .sorts
            .push((trees.clone(), Arc::new(sort::ClusterSort)));
        runtime.participants.push((
            trees,
            Arc::new(TreeMembership::new(
                states.clone(),
                states,
                ctx.event_bus.clone(),
            )),
        ));
        runtime.sensor_parsers = sensor_parsers::all();
        runtime
            .background_tasks
            .push(Box::pin(infra::watering_status_expiry::run(
                cluster_service,
                ctx.organizations.clone(),
                settings.clone(),
                Duration::from_secs(config.just_watered_sweep_interval_secs),
            )));
        runtime.targets = Some(Arc::new(targets::IrrigationTargets::new(clusters.clone())));
        runtime.planning = Some(Arc::new(planning::IrrigationPlanning::new(
            clusters,
            ctx.organizations.clone(),
            settings,
        )));
        runtime.statistics = Some(Arc::new(infra::statistics::IrrigationStatistics::new(
            ctx.pool.clone(),
        )));
        runtime.dashboard = Some(Arc::new(infra::pg_dashboard::IrrigationDashboard::new(
            ctx.pool.clone(),
        )));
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
    fn string_values_from_env_overrides_fill_the_numeric_fields() {
        let config = config_with(&[
            ("modules.irrigation.tree_demand_liters", "90"),
            ("modules.irrigation.just_watered_ttl_secs", "7200"),
        ]);
        let config: IrrigationConfig = config.deserialize().unwrap();
        assert_eq!(config.tree_demand_liters, 90.0);
        assert_eq!(config.just_watered_ttl_secs, 7200);
    }

    #[test]
    fn the_nearest_tree_keys_belong_to_the_trees_module() {
        let config = config_with(&[("modules.irrigation.nearest_tree_max_limit", "7")]);
        assert!(config.deserialize::<IrrigationConfig>().is_err());
    }

    #[test]
    fn irrigation_is_a_task_on_trees() {
        assert_eq!(
            IrrigationModule.kind(),
            domain::module::ModuleKind::Task {
                builds_on: Some(trees_domain::key())
            }
        );
        assert_eq!(
            IrrigationModule.owned_tables(),
            ["tree_clusters", "irrigation_tree_states"]
        );
    }

    #[test]
    fn migrations_ship_all_files() {
        let names: Vec<_> = IrrigationModule
            .migrations()
            .iter()
            .map(|m| m.description.to_string())
            .collect();
        assert_eq!(
            names,
            [
                "split irrigation tree states",
                "index irrigation tree states watering status"
            ]
        );
    }

    #[test]
    fn an_absent_section_yields_the_defaults() {
        let config: IrrigationConfig = config_with(&[]).deserialize().unwrap();
        assert_eq!(config.tree_demand_liters, 80.0);
        assert_eq!(config.just_watered_sweep_interval_secs, 3_600);
    }

    #[test]
    fn the_config_section_meets_the_contract() {
        check_contract::<IrrigationConfig>(
            &key(),
            ("tree_demand_litres", "90"),
            include_str!("../../../../../config/base.yaml"),
        );
    }

    #[test]
    fn key_matches_the_constant() {
        assert_eq!(key().as_str(), KEY);
    }
}
