use serde::{Deserialize, Serialize};
use utoipa::PartialSchema;

use domain::{
    Id,
    organization::Organization,
    sensor::SensorView,
    shared::{
        coordinates::Coordinate,
        geo::BoundingBox,
        provenance::{Provenance, ProviderId},
    },
};
use module_kit::{
    error::ServiceError,
    http::{dto::SortOrderParam, sensor::SensorResponse},
    list::ListSort,
};
use trees_domain::{
    planting_year::PlantingYear,
    tree::{TreeDraft, TreeMarker, TreeSortField, TreeView},
    values::{Species, TreeNumber},
};

/// A street or park tree as inventory: what it is and where it stands.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TreeResponse {
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub id: uuid::Uuid,
    #[schema(example = "2024-01-15T10:30:00+00:00")]
    pub created_at: String,
    #[schema(example = "2024-06-20T14:00:00+00:00")]
    pub updated_at: String,
    #[schema(example = "Quercus robur")]
    pub species: String,
    #[schema(example = "T-2024-0042")]
    pub number: String,
    #[schema(example = 2020, minimum = 1900, maximum = 2100)]
    pub planting_year: i32,
    #[schema(example = 54.7937, minimum = -90.0, maximum = 90.0)]
    pub latitude: f64,
    #[schema(example = 9.4469, minimum = -180.0, maximum = 180.0)]
    pub longitude: f64,
    #[schema(example = "Standort nahe Spielplatz")]
    pub description: String,
    #[schema(nullable)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor: Option<SensorResponse>,
    #[schema(example = "green-ecolution", nullable)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[schema(value_type = Object, nullable)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_information: Option<serde_json::Value>,
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub organization_id: String,
}

impl From<(&TreeView, Option<&SensorView>)> for TreeResponse {
    fn from((tree, sensor): (&TreeView, Option<&SensorView>)) -> Self {
        Self {
            id: tree.id,
            created_at: tree.created_at.to_rfc3339(),
            updated_at: tree.updated_at.to_rfc3339(),
            species: tree.species.clone(),
            number: tree.tree_number.clone(),
            planting_year: tree.planting_year as i32,
            latitude: tree.latitude,
            longitude: tree.longitude,
            description: tree.description.clone().unwrap_or_default(),
            sensor: sensor.map(SensorResponse::from),
            provider: tree.provider.clone(),
            additional_information: tree.additional_info.clone(),
            organization_id: tree.organization_id.to_string(),
        }
    }
}

/// A tree with its distance from a reference point.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TreeWithDistanceResponse {
    pub tree: TreeResponse,
    #[schema(example = 142.5, minimum = 0.0)]
    pub distance_meters: f64,
}

/// The tree list's own sortable columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TreeSortParam {
    Number,
    Species,
    PlantingYear,
}

impl From<TreeSortParam> for TreeSortField {
    fn from(value: TreeSortParam) -> Self {
        match value {
            TreeSortParam::Number => Self::Number,
            TreeSortParam::Species => Self::Species,
            TreeSortParam::PlantingYear => Self::PlantingYear,
        }
    }
}

/// Query parameters for the paginated tree list endpoint.
#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
pub struct TreeListParams {
    #[param(default = 1, minimum = 1, example = 1)]
    #[serde(default = "module_kit::http::pagination::default_page")]
    pub page: u64,
    #[param(default = 25, minimum = 1, maximum = 100, example = 25)]
    #[serde(default = "module_kit::http::pagination::default_per_page")]
    pub per_page: u64,
    #[param(example = "Eiche")]
    pub q: Option<String>,
    #[param(nullable)]
    #[serde(default)]
    pub has_sensor: Option<bool>,
    /// One of the list's own columns or a sort a task module contributes (`<module>.<name>`).
    #[param(nullable, schema_with = ListSort::<TreeSortParam>::schema)]
    pub sort: Option<ListSort<TreeSortParam>>,
    #[param(nullable, inline)]
    pub order: Option<SortOrderParam>,
    /// Repeatable: `?planting_year=2018&planting_year=2020`.
    #[serde(default)]
    pub planting_year: Vec<i32>,
}

/// Query parameters for finding the nearest trees to a given point.
#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
pub struct NearestTreeParams {
    #[param(example = 54.7937, minimum = -90.0, maximum = 90.0)]
    pub lat: f64,
    #[param(example = 9.4469, minimum = -180.0, maximum = 180.0)]
    pub lng: f64,
    #[param(example = 10, minimum = 1, maximum = 100)]
    #[serde(default)]
    pub limit: Option<u64>,
}

/// Non-paginated list of nearest trees with distance information.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct NearestTreeListResponse {
    pub data: Vec<TreeWithDistanceResponse>,
}

/// Request body for creating a new tree.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct TreeCreateRequest {
    #[schema(example = "Quercus robur")]
    pub species: String,
    #[schema(example = "T-2024-0042")]
    pub number: String,
    #[schema(example = 2020, minimum = 1900, maximum = 2100)]
    pub planting_year: i32,
    #[schema(example = 54.7937, minimum = -90.0, maximum = 90.0)]
    pub latitude: f64,
    #[schema(example = 9.4469, minimum = -180.0, maximum = 180.0)]
    pub longitude: f64,
    #[schema(example = "Standort nahe Spielplatz")]
    pub description: String,
    #[schema(example = "green-ecolution", nullable)]
    #[serde(default)]
    pub provider: Option<String>,
    #[schema(value_type = Object, nullable)]
    #[serde(default)]
    pub additional_information: Option<serde_json::Value>,
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000", nullable)]
    #[serde(default)]
    pub organization_id: Option<uuid::Uuid>,
}

impl TreeCreateRequest {
    pub fn into_draft(self, organization_id: Id<Organization>) -> Result<TreeDraft, ServiceError> {
        Ok(TreeDraft {
            planting_year: PlantingYear::new(self.planting_year as u32)?,
            species: Species::new(self.species)?,
            tree_number: TreeNumber::new(self.number)?,
            coordinate: Coordinate::new(self.latitude, self.longitude)?,
            description: if self.description.is_empty() {
                None
            } else {
                Some(self.description)
            },
            provenance: Provenance::new(
                self.provider.map(ProviderId::new).transpose()?,
                self.additional_information,
            ),
            organization_id,
        })
    }
}

/// Request body for updating an existing tree.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct TreeUpdateRequest {
    #[schema(example = "Quercus robur")]
    pub species: String,
    #[schema(example = "T-2024-0042")]
    pub number: String,
    #[schema(example = 2020, minimum = 1900, maximum = 2100)]
    pub planting_year: i32,
    #[schema(example = 54.7937, minimum = -90.0, maximum = 90.0)]
    pub latitude: f64,
    #[schema(example = 9.4469, minimum = -180.0, maximum = 180.0)]
    pub longitude: f64,
    #[schema(example = "Standort nahe Spielplatz")]
    pub description: String,
    #[schema(example = "green-ecolution", nullable)]
    #[serde(default)]
    pub provider: Option<String>,
    #[schema(value_type = Object, nullable)]
    #[serde(default)]
    pub additional_information: Option<serde_json::Value>,
}

impl TreeUpdateRequest {
    pub fn into_draft(self, organization_id: Id<Organization>) -> Result<TreeDraft, ServiceError> {
        TreeCreateRequest {
            species: self.species,
            number: self.number,
            planting_year: self.planting_year,
            latitude: self.latitude,
            longitude: self.longitude,
            description: self.description,
            provider: self.provider,
            additional_information: self.additional_information,
            organization_id: None,
        }
        .into_draft(organization_id)
    }
}

/// Lightweight tree marker for the map.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TreeMarkerResponse {
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub id: uuid::Uuid,
    #[schema(example = 54.7937, minimum = -90.0, maximum = 90.0)]
    pub latitude: f64,
    #[schema(example = 9.4469, minimum = -180.0, maximum = 180.0)]
    pub longitude: f64,
    #[schema(example = "T-2024-0042")]
    pub number: String,
    pub has_sensor: bool,
    /// Owning organization, so a map can tell selectable trees from foreign
    /// ones without a second request.
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub organization_id: uuid::Uuid,
}

impl From<&TreeMarker> for TreeMarkerResponse {
    fn from(m: &TreeMarker) -> Self {
        Self {
            id: m.id,
            latitude: m.latitude,
            longitude: m.longitude,
            number: m.tree_number.clone(),
            has_sensor: m.has_sensor,
            organization_id: m.organization_id,
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TreeMarkerListResponse {
    pub data: Vec<TreeMarkerResponse>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct TreeMarkerQueryParams {
    /// Format: `swLat,swLng,neLat,neLng`. Required.
    #[param(example = "54.78,9.40,54.81,9.46")]
    pub bbox: String,
    /// Repeatable: `?planting_year=2018&planting_year=2020`.
    #[serde(default)]
    pub planting_year: Vec<i32>,
    /// Restricts the markers to trees owned by this organization.
    #[param(example = "0190a8e9-7c4f-7000-8000-000000000000", nullable)]
    #[serde(default)]
    pub organization_id: Option<uuid::Uuid>,
}

impl TreeMarkerQueryParams {
    pub fn parse_bbox(&self) -> Result<BoundingBox, String> {
        let parts: Vec<&str> = self.bbox.split(',').collect();
        if parts.len() != 4 {
            return Err(format!(
                "bbox must be 'swLat,swLng,neLat,neLng' (got {} parts)",
                parts.len()
            ));
        }
        let coordinate = |i: usize, name: &str| -> Result<f64, String> {
            parts[i].trim().parse().map_err(|e| format!("{name}: {e}"))
        };
        BoundingBox::try_new(
            coordinate(0, "sw_lat")?,
            coordinate(1, "sw_lng")?,
            coordinate(2, "ne_lat")?,
            coordinate(3, "ne_lng")?,
        )
        .map_err(|e| e.to_string())
    }
}
