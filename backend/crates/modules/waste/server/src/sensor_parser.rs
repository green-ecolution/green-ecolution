//! Wire format of the simulated distance sensor.

use domain::{sensor::SensorId, sensor_model::SensorModel};
use server::service::{
    sensor_parsers::{PayloadError, SensorPayloadParser, normalize},
    sensor_service::ReadingIngest,
};
use waste_domain::sensor::DISTANCE;

pub const DISTANCE_MODEL: &str = "GE Distance (simuliert)";

pub struct DistanceSensorParser;

impl SensorPayloadParser for DistanceSensorParser {
    fn model_name(&self) -> &'static str {
        DISTANCE_MODEL
    }

    fn parse(
        &self,
        model: &SensorModel,
        body: &serde_json::Value,
        sensor_id: SensorId,
    ) -> Result<ReadingIngest, PayloadError> {
        let centimeters = body
            .get("distance_cm")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| PayloadError("missing distance_cm".into()))?;
        let battery = body.get("battery").and_then(serde_json::Value::as_f64);

        let normalized = [(DISTANCE, Some(centimeters)), ("battery", battery)]
            .into_iter()
            .filter_map(|(ability, value)| normalize(model, ability, 0, value?))
            .collect();

        Ok(ReadingIngest {
            sensor_id,
            raw_payload: body.clone(),
            normalized,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{
        Id,
        sensor_model::{
            AbilityKey, SensorAbility, SensorAbilityUnit, SensorModelAbility, SensorModelName,
        },
    };
    use rust_decimal::Decimal;
    use serde_json::json;

    fn distance_model() -> SensorModel {
        let ability = |key, unit| SensorModelAbility {
            id: uuid::Uuid::now_v7(),
            ability: SensorAbility {
                id: uuid::Uuid::now_v7(),
                key: AbilityKey::new(key).unwrap(),
                unit,
            },
            depth_cm: 0,
        };
        SensorModel {
            id: Id::new_v7(),
            name: SensorModelName::new(DISTANCE_MODEL).unwrap(),
            description: None,
            abilities: vec![
                ability(DISTANCE, SensorAbilityUnit::Centimeter),
                ability("battery", SensorAbilityUnit::Volt),
            ],
        }
    }

    fn sensor() -> SensorId {
        SensorId::new("eui-1").unwrap()
    }

    #[test]
    fn a_flat_payload_yields_a_distance_and_the_battery() {
        let model = distance_model();
        let ingest = DistanceSensorParser
            .parse(
                &model,
                &json!({"device": "eui-1", "distance_cm": 42.0, "battery": 3.6}),
                sensor(),
            )
            .unwrap();
        let values: Vec<_> = ingest
            .normalized
            .iter()
            .map(|v| {
                let a = model.model_ability_by_id(v.model_ability_id).unwrap();
                (a.ability.key.to_string(), v.value)
            })
            .collect();
        assert_eq!(
            values,
            [
                (
                    DISTANCE.to_string(),
                    Decimal::from_f64_retain(42.0).unwrap()
                ),
                (
                    "battery".to_string(),
                    Decimal::from_f64_retain(3.6).unwrap()
                ),
            ]
        );
    }

    #[test]
    fn the_battery_is_optional() {
        let ingest = DistanceSensorParser
            .parse(&distance_model(), &json!({"distance_cm": 42.0}), sensor())
            .unwrap();
        assert_eq!(ingest.normalized.len(), 1);
    }

    #[test]
    fn a_payload_without_distance_is_rejected() {
        assert!(
            DistanceSensorParser
                .parse(&distance_model(), &json!({"battery": 3.6}), sensor())
                .is_err()
        );
    }
}
