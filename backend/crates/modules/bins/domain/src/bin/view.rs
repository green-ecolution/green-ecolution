use chrono::{DateTime, Utc};

use domain::{
    Id,
    organization::Organization,
    sensor::SensorId,
    shared::{coordinates::Coordinate, provenance::Provenance},
};

use crate::bin::Bin;
use crate::values::{BinDepth, BinNumber, BinVolume};

/// Read model for a bin; `created_at` is derived from the v7 id.
#[derive(Debug, Clone)]
pub struct BinView {
    pub id: Id<Bin>,
    pub number: BinNumber,
    pub coordinate: Coordinate,
    pub volume: BinVolume,
    pub depth: BinDepth,
    pub organization_id: Id<Organization>,
    pub provenance: Provenance,
    pub sensor_id: Option<SensorId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
