pub mod cluster;
pub mod dto;
pub mod evaluation;
pub mod sensor;
pub mod state;
pub mod tree_states;

use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use state::IrrigationHttpState;

pub fn public_routes() -> OpenApiRouter<Arc<IrrigationHttpState>> {
    OpenApiRouter::new()
}

pub fn protected_routes() -> OpenApiRouter<Arc<IrrigationHttpState>> {
    OpenApiRouter::new()
        .merge(cluster::routes())
        .merge(evaluation::routes())
        .merge(sensor::routes())
        .merge(tree_states::routes())
}

pub const TAGS: &[(&str, &str)] = &[
    (
        "Tree Clusters",
        "Manage tree clusters — logical groupings of trees that share soil conditions and watering schedules. Clusters are the primary unit for watering plan assignments.",
    ),
    (
        "Evaluation",
        "Aggregated statistics and evaluation data across all managed resources. Provides insights on watering plan coverage by region and vehicle usage.",
    ),
    (
        "IrrigationTreeStates",
        "Watering status, last watering and cluster of trees, for the tree views of the inventory.",
    ),
    (
        "Irrigation",
        "Per-organization irrigation defaults — water demand and just-watered duration — resolved along the organization tree.",
    ),
];
