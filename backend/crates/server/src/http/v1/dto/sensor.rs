use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use domain::sensor_model::SensorModel;
use domain::shared::string_value::NonEmptyString;
use domain::{
    Id,
    organization::Organization,
    sensor::{LorawanCredentials, SensorDraft, SensorId, SensorType, SensorView},
    shared::provenance::{Provenance, ProviderId},
};

use crate::service::{
    ServiceError,
    sensor_service::{SensorDataQuality, SensorService},
};

pub use module_kit::http::sensor::{
    LorawanInfoResponse, SensorAbilityUnitDto, SensorCoordinate, SensorDataResponse,
    SensorModelAbilityResponse, SensorModelSummaryResponse, SensorResponse, SensorTypeResponse,
    SignalResponse, TargetRefDto,
};

use super::{DataHealth, SensorStatus, SortOrderParam};

/// Resolves a batch of raw sensor-id strings (e.g. from a module's read model)
/// into a lookup map keyed by id. Strings that fail [`SensorId`] validation
/// are skipped silently - the caller already produced them, so an invalid
/// value indicates dirty data, not a 400-worthy request error.
pub async fn resolve_sensors_by_str_ids<'a, I>(
    sensor_service: &SensorService,
    raw_ids: I,
) -> Result<HashMap<String, SensorView>, ServiceError>
where
    I: IntoIterator<Item = &'a str>,
{
    let ids: Vec<SensorId> = raw_ids
        .into_iter()
        .filter_map(|s| SensorId::new(s).ok())
        .collect();
    let sensors = sensor_service.view_by_ids(&ids).await?;
    Ok(sensors.into_iter().map(|s| (s.id.clone(), s)).collect())
}

/// LoRaWAN credentials supplied when registering a new sensor. `app_key` is
/// write-only and never echoed back in responses.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LorawanCredentialsRequest {
    #[schema(example = "SN-2024-0001")]
    pub serial_number: String,
    #[schema(example = "a81758fffe0c3b52", min_length = 16, max_length = 16)]
    pub dev_eui: String,
    #[schema(example = "70b3d57ed0000000", min_length = 16, max_length = 16)]
    pub app_eui: String,
    #[schema(
        example = "00112233445566778899aabbccddeeff",
        min_length = 32,
        max_length = 32
    )]
    pub app_key: String,
    #[serde(default)]
    #[schema(nullable)]
    pub at_pin: Option<String>,
    #[serde(default)]
    #[schema(nullable)]
    pub ota_pin: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Object>, nullable)]
    pub config: Option<serde_json::Value>,
}

/// Request body for `POST /sensors` - registers a prepared sensor unit.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateSensorRequest {
    /// Sensor identifier (EUI), 1–64 characters after trimming.
    #[schema(example = "eui-a81758fffe0c3b52")]
    pub id: String,
    pub sensor_type: SensorTypeResponse,
    /// `SensorModel` id; must reference an existing model.
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub model_id: uuid::Uuid,
    #[serde(default)]
    #[schema(example = "tbz", nullable)]
    pub provider: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Object>, nullable)]
    pub additional_information: Option<serde_json::Value>,
    /// Required when `sensor_type = lorawan`.
    #[serde(default)]
    #[schema(nullable)]
    pub lorawan: Option<LorawanCredentialsRequest>,
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000", nullable)]
    #[serde(default)]
    pub organization_id: Option<uuid::Uuid>,
}

impl CreateSensorRequest {
    pub fn into_draft(
        self,
        organization_id: Id<Organization>,
    ) -> Result<SensorDraft, ServiceError> {
        let sensor_type: SensorType = self.sensor_type.into();
        let lorawan = match (sensor_type, self.lorawan) {
            (SensorType::Lorawan, Some(l)) => parse_lorawan(l)?,
            (SensorType::Lorawan, None) => {
                return Err(ServiceError::InvalidInput(
                    "lorawan block required for sensor_type=lorawan".into(),
                ));
            }
        };

        Ok(SensorDraft {
            id: SensorId::new(self.id)?,
            sensor_type,
            model_id: Id::new(self.model_id),
            provenance: Provenance::new(
                self.provider.map(ProviderId::new).transpose()?,
                self.additional_information,
            ),
            lorawan,
            organization_id,
        })
    }
}

fn parse_lorawan(l: LorawanCredentialsRequest) -> Result<LorawanCredentials, ServiceError> {
    hex_field("dev_eui", &l.dev_eui, 16)?;
    hex_field("app_eui", &l.app_eui, 16)?;
    hex_field("app_key", &l.app_key, 32)?;

    Ok(LorawanCredentials {
        serial_number: NonEmptyString::new(l.serial_number, "sensor.lorawan.serial_number", 1, 64)?,
        dev_eui: NonEmptyString::new(l.dev_eui, "sensor.lorawan.dev_eui", 16, 16)?,
        app_eui: NonEmptyString::new(l.app_eui, "sensor.lorawan.app_eui", 16, 16)?,
        app_key: secrecy::SecretString::from(l.app_key),
        at_pin: l.at_pin,
        ota_pin: l.ota_pin,
        config: l.config,
    })
}

fn hex_field(label: &'static str, s: &str, len: usize) -> Result<(), ServiceError> {
    if s.len() != len || !s.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ServiceError::InvalidInput(format!(
            "{label} must be {len} hex characters"
        )));
    }
    Ok(())
}

/// Request body for `POST /sensors/{sensor_id}/activate` - activates a
/// prepared sensor and attaches it to the target.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ActivateSensorRequest {
    pub target: TargetRefDto,
}

/// Request body for `PUT /sensors/{sensor_id}/target` - moves an activated
/// sensor to the given target.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SetSensorTargetRequest {
    pub target: TargetRefDto,
}

/// Full description of a supported sensor model and its abilities.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SensorModelResponse {
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub id: uuid::Uuid,
    #[schema(example = "GE Sensor X1")]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable)]
    pub description: Option<String>,
    pub abilities: Vec<SensorModelAbilityResponse>,
}

impl From<&SensorModel> for SensorModelResponse {
    fn from(m: &SensorModel) -> Self {
        Self {
            id: m.id.value(),
            name: m.name.as_str().to_owned(),
            description: m.description.clone(),
            abilities: m.abilities.iter().map(Into::into).collect(),
        }
    }
}

/// One measurement rejected by the plausibility rules.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SensorQualityIssueResponse {
    /// When the uplink carrying the value was recorded (RFC 3339).
    #[schema(example = "2026-08-20T06:15:00+00:00")]
    pub recorded_at: String,
    /// Measured quantity, e.g. "temperature".
    #[schema(example = "temperature")]
    pub ability: String,
    #[schema(example = 40)]
    pub depth_cm: i32,
    #[schema(example = 6553.5)]
    pub value: f64,
    /// Stable reason code: "out_of_range" or "implausible_jump".
    #[schema(example = "out_of_range")]
    pub reason: String,
}

/// Record that someone reviewed the flagged readings. Everything recorded at
/// or before `at` counts as reviewed.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DataQualityAcknowledgementResponse {
    #[schema(example = "2026-08-28T13:30:00+00:00")]
    pub at: String,
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub by_id: String,
    /// Display name of the reviewer; absent if the account no longer resolves.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "tbz1", nullable)]
    pub by_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sonde bei der Vorbereitung nicht angeschlossen", nullable)]
    pub note: Option<String>,
}

/// Data-quality summary for one sensor.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SensorDataQualityResponse {
    pub health: DataHealth,
    #[schema(example = 3)]
    pub implausible_recent: i64,
    pub issues: Vec<SensorQualityIssueResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable)]
    pub acknowledged: Option<DataQualityAcknowledgementResponse>,
}

impl SensorDataQualityResponse {
    /// `by_name` is resolved by the handler, which owns the user service; the
    /// sensor service deliberately does not depend on it.
    pub fn build(value: SensorDataQuality, by_name: Option<String>) -> Self {
        Self {
            health: value.health.into(),
            implausible_recent: value.implausible_recent,
            issues: value
                .issues
                .into_iter()
                .map(|i| SensorQualityIssueResponse {
                    recorded_at: i.recorded_at.to_rfc3339(),
                    ability: i.ability.as_str().to_owned(),
                    depth_cm: i.depth_cm,
                    value: i.value,
                    reason: i.reason.to_string(),
                })
                .collect(),
            acknowledged: value
                .acknowledged
                .map(|a| DataQualityAcknowledgementResponse {
                    at: a.at.to_rfc3339(),
                    by_id: a.by.to_string(),
                    by_name,
                    note: a.note.map(|n| n.as_str().to_owned()),
                }),
        }
    }
}

/// Body of the acknowledge request. The timestamp is the server's clock, so
/// only the reason travels.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct AcknowledgeDataQualityRequest {
    #[schema(example = "Sonde bei der Vorbereitung nicht angeschlossen", nullable)]
    pub note: Option<String>,
}

/// Query parameters for the paginated sensor list endpoint.
#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SensorListParams {
    #[param(default = 1, minimum = 1, example = 1)]
    #[serde(default = "crate::http::v1::pagination::default_page")]
    pub page: u64,
    #[param(default = 25, minimum = 1, maximum = 100, example = 25)]
    #[serde(default = "crate::http::v1::pagination::default_per_page")]
    pub per_page: u64,
    /// Case-insensitive match on sensor id or model name.
    #[param(example = "eui-a81758")]
    pub q: Option<String>,
    /// Repeatable: `?status=online&status=offline`.
    #[serde(default)]
    pub status: Vec<SensorStatus>,
    /// Repeatable: `?model_id=<uuid>&model_id=<uuid>`.
    #[serde(default)]
    pub model_id: Vec<uuid::Uuid>,
    /// Repeatable: `?data_health=suspect`.
    #[serde(default)]
    pub data_health: Vec<DataHealth>,
    /// Whether the sensor is attached to a target.
    #[param(nullable)]
    #[serde(default)]
    pub attached: Option<bool>,
    /// Only sensors attached to a target of this module.
    #[param(nullable, example = "example")]
    pub module: Option<String>,
    /// Sensor ids. Repeatable: `?id=<eui>&id=<eui>`.
    #[serde(default)]
    pub id: Vec<String>,
    #[param(nullable, inline)]
    pub sort: Option<SensorSortParam>,
    #[param(nullable, inline)]
    pub order: Option<SortOrderParam>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SensorSortParam {
    Id,
    LastReading,
    CreatedAt,
}

impl From<SensorSortParam> for domain::sensor::SensorSortField {
    fn from(param: SensorSortParam) -> Self {
        match param {
            SensorSortParam::Id => Self::Id,
            SensorSortParam::LastReading => Self::LastReading,
            SensorSortParam::CreatedAt => Self::CreatedAt,
        }
    }
}
