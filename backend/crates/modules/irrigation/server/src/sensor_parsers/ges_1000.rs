//! GES-1000: a Dragino RS485 gateway with two capacitive soil-moisture probes.

use domain::{sensor::SensorId, sensor_model::SensorModel};
use irrigation_domain::sensor::SOIL_MOISTURE;
use serde_json::Value;
use server::service::{
    sensor_parsers::{PayloadError, SensorPayloadParser, normalize},
    sensor_service::ReadingIngest,
};

use super::payload::{GenericReadingPayload, PayloadReading};

pub const MODEL: &str = "GES-1000";

pub struct Ges1000Parser;

impl SensorPayloadParser for Ges1000Parser {
    fn model_name(&self) -> &'static str {
        MODEL
    }

    fn parse(
        &self,
        model: &SensorModel,
        body: &Value,
        sensor_id: SensorId,
    ) -> Result<ReadingIngest, PayloadError> {
        let payload: GenericReadingPayload = match serde_json::from_value(body.clone()) {
            Ok(p) => p,
            Err(e) => {
                tracing::trace!(
                    error = %e,
                    "generic ges-1000 payload decode failed; falling back to TTN shape"
                );
                decode_ttn(body, &sensor_id)?
            }
        };
        let raw_payload =
            serde_json::to_value(&payload).map_err(|e| PayloadError(e.to_string()))?;

        let normalized = payload
            .readings
            .iter()
            .filter_map(|r| {
                let value = normalize(model, &r.ability, r.depth, r.value);
                if value.is_none() {
                    tracing::warn!(
                        sensor.ability = %r.ability,
                        sensor.depth_cm = r.depth,
                        "dropping reading with no matching model ability"
                    );
                }
                value
            })
            .collect();

        Ok(ReadingIngest {
            sensor_id,
            raw_payload,
            normalized,
        })
    }
}

/// Depth comes from the probe `id`, not the JSON key position, so swapped
/// probes or reordered keys do not silently invert depths. Battery-only
/// payloads are rejected: they carry nothing to judge the soil by.
fn decode_ttn(
    decoded: &Value,
    sensor_id: &SensorId,
) -> Result<GenericReadingPayload, PayloadError> {
    let battery = decoded.get("battery_v").and_then(Value::as_f64);
    let mut readings = Vec::new();
    for key in ["sensor1", "sensor2"] {
        let Some(s) = decoded.get(key) else { continue };
        let probe_id = s.get("id").and_then(Value::as_i64);
        let Some(depth) = probe_id.and_then(probe_id_to_depth_cm) else {
            tracing::warn!(
                sensor.probe = %key,
                sensor.probe_id = ?probe_id,
                "ges-1000 probe has missing or unknown id; skipping readings"
            );
            continue;
        };
        if let Some(v) = s.get("humidity").and_then(Value::as_f64) {
            readings.push(PayloadReading {
                ability: SOIL_MOISTURE.into(),
                depth,
                value: v,
            });
        }
        if let Some(v) = s.get("temperature").and_then(Value::as_f64) {
            readings.push(PayloadReading {
                ability: "temperature".into(),
                depth,
                value: v,
            });
        }
    }
    if readings.is_empty() {
        return Err(PayloadError(
            "ges-1000 payload has no probe readings (sensor1/sensor2 missing or empty)".into(),
        ));
    }
    if let Some(v) = battery {
        readings.push(PayloadReading {
            ability: "battery".into(),
            depth: 0,
            value: v,
        });
    }
    Ok(GenericReadingPayload {
        device: sensor_id.as_str().to_owned(),
        battery,
        readings,
    })
}

/// GES-1000 firmware assigns id 1 to the 40 cm probe, id 2 to 80 cm.
fn probe_id_to_depth_cm(id: i64) -> Option<i32> {
    match id {
        1 => Some(40),
        2 => Some(80),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensor_parsers::test_support::{decoded, model};
    use domain::sensor_model::SensorAbilityUnit::{Celsius, Percent, Volt};
    use serde_json::json;

    /// Mirrors the production schema set by migration 20260527124126.
    fn ges_1000() -> SensorModel {
        model(
            MODEL,
            &[
                ("soil_moisture", Percent, 40),
                ("soil_moisture", Percent, 80),
                ("temperature", Celsius, 40),
                ("temperature", Celsius, 80),
                ("battery", Volt, 0),
            ],
        )
    }

    fn sensor() -> SensorId {
        SensorId::new("eui-a8404131af5e6451").unwrap()
    }

    #[test]
    fn the_generic_shape_keeps_known_abilities_and_drops_the_rest() {
        let body = json!({
            "device": "eui-ges",
            "battery": 3.7,
            "readings": [
                {"ability": "soil_moisture", "depth": 40, "value": 42.0},
                {"ability": "soil_moisture", "depth": 80, "value": 25.0},
                {"ability": "salinity",      "depth": 40, "value": 1.0},
                {"ability": "soil_moisture", "depth": 99, "value": 9.0},
            ]
        });
        let model = ges_1000();
        let ingest = Ges1000Parser.parse(&model, &body, sensor()).unwrap();
        assert_eq!(
            decoded(&model, &ingest.normalized),
            [
                ("soil_moisture".to_string(), 40, 42.0),
                ("soil_moisture".to_string(), 80, 25.0),
            ]
        );
    }

    #[test]
    fn the_ttn_sensor_pair_yields_moisture_temperature_and_battery() {
        let body = json!({
            "avgHumid": 47.5,
            "avgTemperature": 18.6,
            "battery_v": 3.582,
            "sensor1": { "humidity": 43.5, "id": 1, "temperature": 18.5 },
            "sensor2": { "humidity": 51.6, "id": 2, "temperature": 18.7 }
        });
        let model = ges_1000();
        let ingest = Ges1000Parser.parse(&model, &body, sensor()).unwrap();
        assert_eq!(
            decoded(&model, &ingest.normalized),
            [
                ("soil_moisture".to_string(), 40, 43.5),
                ("temperature".to_string(), 40, 18.5),
                ("soil_moisture".to_string(), 80, 51.6),
                ("temperature".to_string(), 80, 18.7),
                ("battery".to_string(), 0, 3.582),
            ]
        );
    }

    #[test]
    fn decode_ttn_maps_probe_id_to_depth_regardless_of_key_order() {
        // Inverted key/id order would have flipped depths under positional mapping.
        let body = json!({
            "sensor1": { "humidity": 51.6, "id": 2, "temperature": 18.7 },
            "sensor2": { "humidity": 43.5, "id": 1, "temperature": 18.5 }
        });
        let payload = decode_ttn(&body, &sensor()).unwrap();
        let moisture: Vec<_> = payload
            .readings
            .iter()
            .filter(|r| r.ability == SOIL_MOISTURE)
            .map(|r| (r.depth, r.value))
            .collect();
        assert_eq!(moisture, [(80, 51.6), (40, 43.5)]);
    }

    #[test]
    fn decode_ttn_skips_probe_with_unknown_id() {
        let body = json!({
            "sensor1": { "humidity": 43.5, "id": 1, "temperature": 18.5 },
            "sensor2": { "humidity": 99.9, "id": 7, "temperature": 99.9 }
        });
        let payload = decode_ttn(&body, &sensor()).unwrap();
        assert_eq!(payload.readings.len(), 2);
        assert!(payload.readings.iter().all(|r| r.depth == 40));
    }

    #[test]
    fn decode_ttn_rejects_empty_payload() {
        let body = json!({ "avgHumid": 0.0, "avgTemperature": 0.0 });
        assert!(decode_ttn(&body, &sensor()).is_err());
    }

    #[test]
    fn decode_ttn_rejects_battery_only_payload() {
        assert!(decode_ttn(&json!({ "battery_v": 3.58 }), &sensor()).is_err());
    }
}
