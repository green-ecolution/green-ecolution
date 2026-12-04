use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

use axum::extract::State;
use domain::Id;
use module_kit::settings::FieldResolution;
use serde::{Deserialize, Serialize};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    http::{
        AppState,
        auth::extractor::AuthUserExtractor,
        extractors::{Json, Path},
        v1::error::ErrorBody,
    },
    service::ServiceError,
};

pub fn routes() -> OpenApiRouter<Arc<AppState>> {
    OpenApiRouter::new().routes(routes!(get_module_settings, update_module_settings))
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ModuleSettingField {
    /// The value in force.
    #[schema(value_type = Object)]
    pub value: serde_json::Value,
    /// The value that would apply without the organization's own one.
    #[schema(value_type = Object)]
    pub inherited_value: serde_json::Value,
    /// Unit the module declared for the value, e.g. `s` or `%`.
    pub unit: String,
}

/// One entry per setting the module declares, keyed by the setting's key.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[serde(transparent)]
pub struct ModuleSettingsResponse(pub BTreeMap<String, ModuleSettingField>);

/// Keys the module declares, each with a value or `null`. A key left out or
/// sent as `null` stays as it is.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(transparent)]
#[schema(value_type = HashMap<String, Object>)]
pub struct ModuleSettingsUpdateRequest(pub HashMap<String, Option<serde_json::Value>>);

impl From<Vec<FieldResolution>> for ModuleSettingsResponse {
    fn from(fields: Vec<FieldResolution>) -> Self {
        Self(
            fields
                .into_iter()
                .map(|field| {
                    (
                        field.key.to_string(),
                        ModuleSettingField {
                            value: field.value,
                            inherited_value: field.inherited,
                            unit: field.unit.to_string(),
                        },
                    )
                })
                .collect(),
        )
    }
}

#[utoipa::path(get, path = "/organizations/{org_id}/settings/{module_key}", tag = "Settings",
    operation_id = "getModuleSettings",
    summary = "Read a module's settings for an organization",
    description = "Each declared setting carries the value in force, the value that would apply without this organization's own one, and its unit. Requires setting:read and the module released for the caller.",
    params(
        ("org_id" = Uuid, Path, description = "Organization id"),
        ("module_key" = String, Path, description = "Key of the module"),
    ),
    responses(
        (status = 200, description = "The resolved settings", body = ModuleSettingsResponse),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden, or the module is released nowhere the caller reaches", body = ErrorBody),
        (status = 404, description = "Unknown organization, or a module without settings", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(organization.id = %org_id, module = %module_key))]
pub async fn get_module_settings(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path((org_id, module_key)): Path<(Uuid, String)>,
) -> Result<Json<ModuleSettingsResponse>, ServiceError> {
    let fields = state
        .module_settings
        .read(user.caller(), &module_key, Id::new(org_id))
        .await?;
    Ok(Json(fields.into()))
}

#[utoipa::path(put, path = "/organizations/{org_id}/settings/{module_key}", tag = "Settings",
    operation_id = "updateModuleSettings",
    summary = "Set a module's settings for an organization",
    description = "A setting left out or sent as null stays as it is. Sending the value the organization would inherit drops its own value, so it follows its parent again. Requires setting:update and the module switched on in the organization.",
    params(
        ("org_id" = Uuid, Path, description = "Organization id"),
        ("module_key" = String, Path, description = "Key of the module"),
    ),
    request_body = ModuleSettingsUpdateRequest,
    responses(
        (status = 200, description = "Updated", body = ModuleSettingsResponse),
        (status = 400, description = "Unknown setting, wrong type or value outside its range", body = ErrorBody),
        (status = 401, description = "Unauthorized", body = ErrorBody),
        (status = 403, description = "Forbidden, or the module is switched off here", body = ErrorBody),
        (status = 404, description = "Unknown organization, or a module without settings", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(organization.id = %org_id, module = %module_key))]
pub async fn update_module_settings(
    State(state): State<Arc<AppState>>,
    user: AuthUserExtractor,
    Path((org_id, module_key)): Path<(Uuid, String)>,
    Json(req): Json<ModuleSettingsUpdateRequest>,
) -> Result<Json<ModuleSettingsResponse>, ServiceError> {
    let fields = state
        .module_settings
        .update(user.caller(), &module_key, Id::new(org_id), req.0)
        .await?;
    Ok(Json(fields.into()))
}
