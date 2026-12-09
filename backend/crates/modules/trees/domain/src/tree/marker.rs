use uuid::Uuid;

/// Lightweight projection of a tree for map markers: position, label, whether a
/// sensor exists and the owning organization. Not an aggregate hydration target.
#[derive(Debug, Clone)]
pub struct TreeMarker {
    pub id: Uuid,
    pub latitude: f64,
    pub longitude: f64,
    pub tree_number: String,
    pub has_sensor: bool,
    pub organization_id: Uuid,
}
