use serde::Serialize;

use super::WateringStatus;
use crate::infra::pg_tree_state::TreeStateView;

/// What irrigation knows about one tree.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TreeStateResponse {
    pub watering_status: WateringStatus,
    #[schema(example = "2024-07-10T08:00:00+00:00", nullable)]
    pub last_watered: Option<String>,
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000", nullable)]
    pub cluster_id: Option<uuid::Uuid>,
    #[schema(example = "Stadtpark", nullable)]
    pub cluster_name: Option<String>,
}

impl From<TreeStateView> for TreeStateResponse {
    fn from(view: TreeStateView) -> Self {
        Self {
            watering_status: view.watering_status.into(),
            last_watered: view.last_watered.map(|at| at.to_rfc3339()),
            cluster_id: view.cluster_id,
            cluster_name: view.cluster_name,
        }
    }
}
