pub mod bin_states;
pub mod dto;
pub mod state;

use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use state::WasteHttpState;

pub fn protected_routes() -> OpenApiRouter<Arc<WasteHttpState>> {
    OpenApiRouter::new().merge(bin_states::routes())
}

pub const TAGS: &[(&str, &str)] = &[(
    "WasteBinStates",
    "Fill state and emptying of bins, judged by the rules of each bin's organization.",
)];
