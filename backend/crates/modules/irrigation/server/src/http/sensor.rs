use std::sync::Arc;

use axum::extract::State;
use domain::Id;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{
    dto::cluster::{SoilMoistureParams, SoilMoistureSeriesResponse},
    state::IrrigationHttpState,
};
use module_kit::{
    error::ServiceError,
    http::{
        auth::AuthUserExtractor,
        error::ErrorBody,
        extractors::{Json, Query, SensorIdPath},
        responses::ReadResponses,
    },
};

pub fn routes() -> OpenApiRouter<Arc<IrrigationHttpState>> {
    OpenApiRouter::new().routes(routes!(get_sensor_soil_moisture))
}

#[utoipa::path(get, path = "/sensors/{sensor_id}/soil-moisture", tag = "Sensors",
    operation_id = "getSensorSoilMoisture",
    summary = "Bucketed soil-moisture series for a sensor",
    description = "Aggregates the sensor's volumetric soil-moisture readings (mean/min/max per probe \
        depth and time bucket). Stress thresholds and the REW condition series are derived from the \
        soil condition of the linked tree's cluster and are empty when the sensor is not linked or \
        the soil is unknown.",
    params(("sensor_id" = String, Path, description = "Sensor ID"), SoilMoistureParams),
    responses(
        (status = 200, description = "Aggregated soil-moisture series", body = SoilMoistureSeriesResponse),
        ReadResponses,
        (status = 400, description = "Invalid query parameter or `X-Organization-Scope` header (codes `request.validation_failed`, `organization_scope.invalid`)", body = ErrorBody),
    )
)]
#[tracing::instrument(level = "info", skip_all, fields(sensor.id = %sensor_id))]
pub async fn get_sensor_soil_moisture(
    State(state): State<Arc<IrrigationHttpState>>,
    user: AuthUserExtractor,
    SensorIdPath(sensor_id): SensorIdPath,
    Query(params): Query<SoilMoistureParams>,
) -> Result<Json<SoilMoistureSeriesResponse>, ServiceError> {
    let sensor = state.sensors.view_by_id(&sensor_id).await?;
    state
        .sensors_access
        .read(user.caller(), Id::new(sensor.organization_id))
        .await?;
    let (from, to, bucket) = params.resolve()?;
    let overview = state
        .sensor_overview
        .soil_moisture_overview(&sensor_id, from, to, bucket)
        .await?;
    Ok(Json(SoilMoistureSeriesResponse::from(overview)))
}
