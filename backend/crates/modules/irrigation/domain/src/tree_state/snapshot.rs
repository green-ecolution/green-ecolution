use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::watering_status::WateringStatus;

/// Unvalidated field values, used only to rebuild the aggregate.
#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct TreeStateSnapshot {
    pub tree_id: Uuid,
    pub cluster_id: Option<Uuid>,
    pub watering_status: WateringStatus,
    pub last_watered: Option<DateTime<Utc>>,
}
