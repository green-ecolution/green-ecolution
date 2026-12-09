use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use domain::shared::distance::Distance;

/// HTTP-side read model for a tree, in primitive types; `created_at` is derived
/// from the UUID v7 `id`.
#[derive(Debug, Clone)]
pub struct TreeView {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub sensor_id: Option<String>,
    pub planting_year: u32,
    pub species: String,
    pub tree_number: String,
    pub latitude: f64,
    pub longitude: f64,
    pub description: Option<String>,
    pub provider: Option<String>,
    pub additional_info: Option<Value>,
    pub organization_id: Uuid,
}

/// A [`TreeView`] annotated with the distance from the query point.
#[derive(Debug, Clone)]
pub struct TreeViewWithDistance {
    pub tree: TreeView,
    pub distance: Distance,
}
