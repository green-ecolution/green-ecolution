use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Unvalidated field values, used only to rebuild the aggregate.
#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct BinStateSnapshot {
    pub bin_id: Uuid,
    pub fill_fraction: Option<f64>,
    pub fill_measured_at: Option<DateTime<Utc>>,
    pub last_emptied_at: Option<DateTime<Utc>>,
}
