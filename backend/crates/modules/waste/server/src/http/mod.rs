use utoipa_axum::router::OpenApiRouter;

/// Waste serves no routes of its own yet; bins are served by the bins inventory.
pub fn protected_routes() -> OpenApiRouter {
    OpenApiRouter::new()
}

pub const TAGS: &[(&str, &str)] = &[];
