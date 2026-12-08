pub mod dto;
pub mod plugin_ingest;
pub mod state;
pub mod tree;

use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use state::TreesHttpState;

/// Authenticated by a plugin key rather than a user session.
pub fn public_routes() -> OpenApiRouter<Arc<TreesHttpState>> {
    plugin_ingest::routes()
}

pub fn protected_routes() -> OpenApiRouter<Arc<TreesHttpState>> {
    OpenApiRouter::new().merge(tree::routes())
}

pub const TAGS: &[(&str, &str)] = &[(
    "Trees",
    "Manage street and park trees as inventory: species, number, planting year, location and the attached sensor. Task modules built on trees keep their own state per tree.",
)];
