use serde::{Deserialize, Serialize};
use uuid::Uuid;

use bins_domain::{
    bin::{BinDraft, BinUpdate, BinView},
    values::{BinDepth, BinNumber, BinVolume},
};
use domain::{
    Id,
    organization::Organization,
    shared::{coordinates::Coordinate, error::ValidationError, provenance::Provenance},
};

/// A bin as inventory: where it stands and how big it is.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BinResponse {
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub id: Uuid,
    #[schema(example = "K-12")]
    pub number: String,
    #[schema(example = 54.7937, minimum = -90.0, maximum = 90.0)]
    pub latitude: f64,
    #[schema(example = 9.4469, minimum = -180.0, maximum = 180.0)]
    pub longitude: f64,
    #[schema(example = 1100.0)]
    pub volume_liters: f64,
    /// Inner height; the distance a level sensor reads when the bin is empty.
    #[schema(example = 120)]
    pub depth_cm: i32,
    pub organization_id: Uuid,
    #[schema(example = "green-ecolution", nullable)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[schema(example = "eui-a81758fffe0c3b52", nullable)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensor_id: Option<String>,
    #[schema(example = "2026-10-27T10:30:00+00:00")]
    pub created_at: String,
    #[schema(example = "2026-10-27T10:30:00+00:00")]
    pub updated_at: String,
}

impl From<&BinView> for BinResponse {
    fn from(bin: &BinView) -> Self {
        Self {
            id: bin.id.value(),
            number: bin.number.as_str().to_owned(),
            latitude: bin.coordinate.latitude(),
            longitude: bin.coordinate.longitude(),
            volume_liters: bin.volume.liters(),
            depth_cm: bin.depth.centimeters() as i32,
            organization_id: bin.organization_id.value(),
            provider: bin.provenance.provider().map(|p| p.as_str().to_owned()),
            sensor_id: bin.sensor_id.as_ref().map(|s| s.as_str().to_owned()),
            created_at: bin.created_at.to_rfc3339(),
            updated_at: bin.updated_at.to_rfc3339(),
        }
    }
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct BinCreateRequest {
    #[schema(example = "K-12")]
    pub number: String,
    #[schema(example = 54.7937, minimum = -90.0, maximum = 90.0)]
    pub latitude: f64,
    #[schema(example = 9.4469, minimum = -180.0, maximum = 180.0)]
    pub longitude: f64,
    #[schema(example = 1100.0, minimum = 1.0, maximum = 100000.0)]
    pub volume_liters: f64,
    #[schema(example = 120, minimum = 1, maximum = 1000)]
    pub depth_cm: i32,
    /// Defaults to the caller's own organization.
    #[schema(nullable)]
    #[serde(default)]
    pub organization_id: Option<Uuid>,
}

impl BinCreateRequest {
    pub fn into_draft(self, org: Id<Organization>) -> Result<BinDraft, ValidationError> {
        Ok(BinDraft {
            number: BinNumber::new(self.number)?,
            coordinate: Coordinate::new(self.latitude, self.longitude)?,
            volume: BinVolume::new(self.volume_liters)?,
            depth: BinDepth::new(i64::from(self.depth_cm))?,
            organization_id: org,
            provenance: Provenance::default(),
        })
    }
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct BinUpdateRequest {
    #[schema(example = "K-12")]
    pub number: String,
    #[schema(example = 54.7937, minimum = -90.0, maximum = 90.0)]
    pub latitude: f64,
    #[schema(example = 9.4469, minimum = -180.0, maximum = 180.0)]
    pub longitude: f64,
    #[schema(example = 1100.0, minimum = 1.0, maximum = 100000.0)]
    pub volume_liters: f64,
    #[schema(example = 120, minimum = 1, maximum = 1000)]
    pub depth_cm: i32,
}

impl TryFrom<BinUpdateRequest> for BinUpdate {
    type Error = ValidationError;

    fn try_from(req: BinUpdateRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            number: BinNumber::new(req.number)?,
            coordinate: Coordinate::new(req.latitude, req.longitude)?,
            volume: BinVolume::new(req.volume_liters)?,
            depth: BinDepth::new(i64::from(req.depth_cm))?,
        })
    }
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct BinListParams {
    #[param(default = 1, minimum = 1, example = 1)]
    #[serde(default = "module_kit::http::pagination::default_page")]
    pub page: u64,
    #[param(default = 25, minimum = 1, maximum = 100, example = 25)]
    #[serde(default = "module_kit::http::pagination::default_per_page")]
    pub per_page: u64,
    /// Case-insensitive substring of the bin number.
    #[param(example = "K-1")]
    pub number: Option<String>,
    pub organization_id: Option<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn view() -> BinView {
        BinView {
            id: Id::new_v7(),
            number: BinNumber::new("K-1").unwrap(),
            coordinate: Coordinate::new(54.79, 9.44).unwrap(),
            volume: BinVolume::new(1100.0).unwrap(),
            depth: BinDepth::new(120).unwrap(),
            organization_id: Id::new_v7(),
            provenance: Provenance::default(),
            sensor_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn fields_are_snake_case_and_carry_no_fill() {
        let json = serde_json::to_value(BinResponse::from(&view())).unwrap();
        for key in ["volume_liters", "depth_cm", "organization_id", "created_at"] {
            assert!(json.get(key).is_some(), "{key} missing in {json}");
        }
        for key in ["fill_state", "fill_percent", "last_emptied_at"] {
            assert!(json.get(key).is_none(), "{key} present in {json}");
        }
    }

    #[test]
    fn an_invalid_depth_names_the_bins_field() {
        let req = BinUpdateRequest {
            number: "K-1".into(),
            latitude: 54.79,
            longitude: 9.44,
            volume_liters: 1100.0,
            depth_cm: 0,
        };
        let err = BinUpdate::try_from(req).unwrap_err();
        assert!(matches!(
            err,
            ValidationError::OutOfRange {
                field: "bins.bin.depth",
                ..
            }
        ));
    }
}
