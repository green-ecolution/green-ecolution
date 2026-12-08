pub mod bin;
pub mod dto;
pub mod state;

use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use state::BinsHttpState;

pub fn protected_routes() -> OpenApiRouter<Arc<BinsHttpState>> {
    OpenApiRouter::new().merge(bin::routes())
}

pub const TAGS: &[(&str, &str)] = &[(
    "Bins",
    "Manage containers as inventory: their number, location, volume and depth. Task modules built on bins, such as waste collection, keep their own state per bin.",
)];
