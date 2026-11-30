//! EcoDrizzler: three Watermark probes plus an SMT-100 at 15 cm.

use domain::{
    sensor::{SensorId, repository::NormalizedValue},
    sensor_model::SensorModel,
};
use irrigation_domain::sensor::SOIL_TENSION;
use serde_json::Value;
use server::service::{
    sensor_parsers::{PayloadError, SensorPayloadParser, normalize},
    sensor_service::ReadingIngest,
};

use super::{
    payload::{EcoDrizzlerPayload, WatermarkPayload},
    pick_f64, pick_string,
};

pub const MODEL: &str = "EcoDrizzler";

/// Depth of the SMT-100 probe that reports temperature and humidity.
const CLIMATE_DEPTH_CM: i32 = 15;

pub struct EcoDrizzlerParser;

impl SensorPayloadParser for EcoDrizzlerParser {
    fn model_name(&self) -> &'static str {
        MODEL
    }

    fn parse(
        &self,
        model: &SensorModel,
        body: &Value,
        sensor_id: SensorId,
    ) -> Result<ReadingIngest, PayloadError> {
        let payload: EcoDrizzlerPayload = match serde_json::from_value(body.clone()) {
            Ok(p) => p,
            Err(_) => decode_ttn(body)?,
        };
        let raw_payload =
            serde_json::to_value(&payload).map_err(|e| PayloadError(e.to_string()))?;
        Ok(ReadingIngest {
            sensor_id,
            raw_payload,
            normalized: normalized(model, &payload),
        })
    }
}

fn normalized(model: &SensorModel, payload: &EcoDrizzlerPayload) -> Vec<NormalizedValue> {
    payload
        .watermarks
        .iter()
        .map(|w| (SOIL_TENSION, w.depth, f64::from(w.centibar)))
        .chain([
            ("temperature", CLIMATE_DEPTH_CM, payload.temperature),
            ("humidity", CLIMATE_DEPTH_CM, payload.humidity),
        ])
        .filter_map(|(ability, depth, value)| normalize(model, ability, depth, value))
        .collect()
}

/// Translates the legacy TTN-decoded EcoDrizzler shape (Resistance/CB pairs)
/// into the flat [`EcoDrizzlerPayload`] schema, so deployments that still
/// emit the old key-per-depth layout keep working.
fn decode_ttn(decoded: &Value) -> Result<EcoDrizzlerPayload, PayloadError> {
    Ok(EcoDrizzlerPayload {
        device: pick_string(decoded, "deviceName")?,
        battery: pick_f64(decoded, "batteryVoltage")?,
        humidity: pick_f64(decoded, "waterContent")?,
        temperature: pick_f64(decoded, "temperature")?,
        latitude: pick_f64(decoded, "latitude")?,
        longitude: pick_f64(decoded, "longitude")?,
        watermarks: vec![
            watermark_at(decoded, 30, "WM30_Resistance", "WM30_CB")?,
            watermark_at(decoded, 60, "WM60_Resistance", "WM60_CB")?,
            watermark_at(decoded, 90, "WM90_Resistance", "WM90_CB")?,
        ],
    })
}

fn watermark_at(
    v: &Value,
    depth: i32,
    res_key: &str,
    cb_key: &str,
) -> Result<WatermarkPayload, PayloadError> {
    Ok(WatermarkPayload {
        depth,
        resistance: pick_f64(v, res_key)? as i32,
        centibar: pick_f64(v, cb_key)? as i32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensor_parsers::test_support::{decoded, model};
    use domain::sensor_model::SensorAbilityUnit::{Celsius, Centibar, Percent};
    use serde_json::json;

    fn eco_drizzler() -> SensorModel {
        model(
            MODEL,
            &[
                ("soil_tension", Centibar, 30),
                ("soil_tension", Centibar, 60),
                ("soil_tension", Centibar, 90),
                ("temperature", Celsius, 15),
                ("humidity", Percent, 15),
            ],
        )
    }

    fn sensor() -> SensorId {
        SensorId::new("eui-eco").unwrap()
    }

    #[test]
    fn a_flat_payload_yields_the_watermarks_and_the_climate_values() {
        let body = json!({
            "device": "eui-eco",
            "battery": 3.6,
            "humidity": 0.4,
            "temperature": 18.0,
            "latitude": 53.55,
            "longitude": 9.99,
            "watermarks": [
                {"depth": 30, "resistance": 0, "centibar": 25},
                {"depth": 60, "resistance": 0, "centibar": 30},
                {"depth": 90, "resistance": 0, "centibar": 35},
            ]
        });
        let model = eco_drizzler();
        let ingest = EcoDrizzlerParser.parse(&model, &body, sensor()).unwrap();
        assert_eq!(
            decoded(&model, &ingest.normalized),
            [
                ("soil_tension".to_string(), 30, 25.0),
                ("soil_tension".to_string(), 60, 30.0),
                ("soil_tension".to_string(), 90, 35.0),
                ("temperature".to_string(), 15, 18.0),
                ("humidity".to_string(), 15, 0.4),
            ]
        );
        assert_eq!(ingest.raw_payload["watermarks"][1]["centibar"], 30);
    }

    #[test]
    fn the_legacy_ttn_shape_is_translated() {
        let body = json!({
            "deviceName": "eui-eco",
            "batteryVoltage": 3.6,
            "waterContent": 0.4,
            "temperature": 18.0,
            "latitude": 53.55,
            "longitude": 9.99,
            "WM30_Resistance": 1200.0, "WM30_CB": 12.0,
            "WM60_Resistance": 1500.0, "WM60_CB": 15.0,
            "WM90_Resistance": 1800.0, "WM90_CB": 18.0,
        });
        let model = eco_drizzler();
        let ingest = EcoDrizzlerParser.parse(&model, &body, sensor()).unwrap();
        let tension: Vec<_> = decoded(&model, &ingest.normalized)
            .into_iter()
            .filter(|(a, _, _)| a == "soil_tension")
            .map(|(_, d, v)| (d, v))
            .collect();
        assert_eq!(tension, [(30, 12.0), (60, 15.0), (90, 18.0)]);
        assert_eq!(ingest.raw_payload["watermarks"][0]["resistance"], 1200);
    }

    #[test]
    fn a_watermark_at_an_unknown_depth_is_not_stored() {
        let body = json!({
            "device": "eui-eco", "battery": 3.6, "humidity": 0.4, "temperature": 18.0,
            "latitude": 0.0, "longitude": 0.0,
            "watermarks": [{"depth": 45, "resistance": 0, "centibar": 25}]
        });
        let model = eco_drizzler();
        let ingest = EcoDrizzlerParser.parse(&model, &body, sensor()).unwrap();
        assert!(
            decoded(&model, &ingest.normalized)
                .iter()
                .all(|(a, _, _)| a != "soil_tension")
        );
    }

    #[test]
    fn a_body_in_neither_shape_is_rejected() {
        assert!(
            EcoDrizzlerParser
                .parse(&eco_drizzler(), &json!({"device": "x"}), sensor())
                .is_err()
        );
    }
}
