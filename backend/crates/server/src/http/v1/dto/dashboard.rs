use std::collections::BTreeMap;

use domain::module::Severity;
use serde::Serialize;
use uuid::Uuid;

use super::sensor::TargetRefDto;
use crate::service::dashboard_service::{
    AttentionSubject, Dashboard, DashboardAttentionRow, DashboardFigureRow, DashboardTotalRow,
};

#[derive(Debug, Clone, Copy, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeverityResponse {
    Critical,
    Warning,
}

impl From<Severity> for SeverityResponse {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Critical => Self::Critical,
            Severity::Warning => Self::Warning,
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DashboardFigureResponse {
    /// Key of the module that delivers the figure; `null` for the core.
    #[schema(nullable)]
    pub module: Option<String>,
    #[schema(example = "sensor_offline")]
    pub kind: String,
    pub count: i64,
    /// Set when the figure asks for attention.
    #[schema(nullable)]
    pub severity: Option<SeverityResponse>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DashboardAttentionResponse {
    /// Key of the module that delivers the item; `null` for the core.
    #[schema(nullable)]
    pub module: Option<String>,
    /// The module's object the item is about; `null` for a core sensor.
    #[schema(nullable)]
    pub target: Option<TargetRefDto>,
    /// Set for a core sensor item, which has no UUID target.
    #[schema(nullable, example = "a81758fffe0c3b52")]
    pub sensor_id: Option<String>,
    pub label: String,
    pub organization_id: Uuid,
    pub severity: SeverityResponse,
    /// 0.0 to 1.0; higher comes first within one severity.
    pub weight: f64,
    #[schema(example = "sensor_offline")]
    pub reason_code: String,
    /// Numbers the client puts into the reason text, e.g. `hours`.
    pub reason_values: BTreeMap<String, i64>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DashboardTotalResponse {
    /// Key of the module that delivers the total; `null` for the core.
    #[schema(nullable)]
    pub module: Option<String>,
    #[schema(example = "vehicle")]
    pub kind: String,
    pub count: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DashboardResponse {
    pub figures: Vec<DashboardFigureResponse>,
    pub attention: Vec<DashboardAttentionResponse>,
    pub totals: Vec<DashboardTotalResponse>,
}

impl From<&DashboardFigureRow> for DashboardFigureResponse {
    fn from(row: &DashboardFigureRow) -> Self {
        Self {
            module: row.module.as_ref().map(ToString::to_string),
            kind: row.kind.to_owned(),
            count: row.count,
            severity: row.severity.map(Into::into),
        }
    }
}

impl From<&DashboardAttentionRow> for DashboardAttentionResponse {
    fn from(row: &DashboardAttentionRow) -> Self {
        let (target, sensor_id) = match &row.subject {
            AttentionSubject::Target(target) => (Some(TargetRefDto::from(target)), None),
            AttentionSubject::Sensor(id) => (None, Some(id.clone())),
        };
        Self {
            module: row.module.as_ref().map(ToString::to_string),
            target,
            sensor_id,
            label: row.label.clone(),
            organization_id: row.organization_id.value(),
            severity: row.severity.into(),
            weight: row.weight,
            reason_code: row.reason_code.to_owned(),
            reason_values: row
                .reason_values
                .iter()
                .map(|(k, v)| ((*k).to_owned(), *v))
                .collect(),
        }
    }
}

impl From<&DashboardTotalRow> for DashboardTotalResponse {
    fn from(row: &DashboardTotalRow) -> Self {
        Self {
            module: row.module.as_ref().map(ToString::to_string),
            kind: row.kind.to_owned(),
            count: row.count,
        }
    }
}

impl From<&Dashboard> for DashboardResponse {
    fn from(dashboard: &Dashboard) -> Self {
        Self {
            figures: dashboard.figures.iter().map(Into::into).collect(),
            attention: dashboard.attention.iter().map(Into::into).collect(),
            totals: dashboard.totals.iter().map(Into::into).collect(),
        }
    }
}
