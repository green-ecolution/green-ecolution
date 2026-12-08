use serde_json::Value;
use uuid::Uuid;

/// Raw DB-row mapping used exclusively for aggregate rehydration.
#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct TreeSnapshot {
    pub id: Uuid,
    pub planting_year: i32,
    pub species: String,
    pub tree_number: String,
    pub latitude: f64,
    pub longitude: f64,
    pub description: Option<String>,
    pub provider: Option<String>,
    pub additional_info: Option<Value>,
    pub organization_id: Uuid,
}
