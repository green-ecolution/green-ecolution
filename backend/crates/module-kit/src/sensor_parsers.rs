//! Parsers that modules contribute for their own sensor models. The MQTT
//! ingestor only unwraps the envelope; decoding the body is up to the parser
//! registered for the sensor's model.

use domain::{
    sensor::{SensorId, repository::NormalizedValue},
    sensor_model::SensorModel,
};
use rust_decimal::Decimal;

/// Input for a reading ingest. A payload parser builds this from the raw
/// bytes plus the looked-up model so the ingest stays agnostic of any wire
/// format.
#[derive(Debug)]
pub struct ReadingIngest {
    pub sensor_id: SensorId,
    pub raw_payload: serde_json::Value,
    /// One value per model ability the uplink carried.
    pub normalized: Vec<NormalizedValue>,
}

pub trait SensorPayloadParser: Send + Sync {
    /// Exact `sensor_models.name` this parser decodes.
    fn model_name(&self) -> &'static str;

    /// `normalized` must carry one value per model ability the uplink holds;
    /// [`normalize`] finds the model ability for a key and depth.
    fn parse(
        &self,
        model: &SensorModel,
        body: &serde_json::Value,
        sensor_id: SensorId,
    ) -> Result<ReadingIngest, PayloadError>;
}

/// `None` when the model has no such ability at that depth; the value is then
/// not stored.
pub fn normalize(
    model: &SensorModel,
    ability: &str,
    depth_cm: i32,
    value: f64,
) -> Option<NormalizedValue> {
    Some(NormalizedValue {
        model_ability_id: model.ability_id_for(ability, depth_cm)?,
        value: Decimal::from_f64_retain(value).unwrap_or_default(),
        issue: None,
    })
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct PayloadError(pub String);

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{
        Id,
        sensor_model::{
            AbilityKey, SensorAbility, SensorAbilityUnit, SensorModelAbility, SensorModelName,
        },
    };

    #[test]
    fn normalize_finds_the_model_ability_by_key_and_depth() {
        let mapping = uuid::Uuid::now_v7();
        let model = SensorModel {
            id: Id::new_v7(),
            name: SensorModelName::new("Level-1").unwrap(),
            description: None,
            abilities: vec![SensorModelAbility {
                id: mapping,
                ability: SensorAbility {
                    id: uuid::Uuid::now_v7(),
                    key: AbilityKey::new("level").unwrap(),
                    unit: SensorAbilityUnit::Centimeter,
                },
                depth_cm: 0,
            }],
        };
        let value = normalize(&model, "level", 0, 12.5).expect("known ability");
        assert_eq!(value.model_ability_id, mapping);
        assert_eq!(value.value, Decimal::new(125, 1));
        assert!(normalize(&model, "level", 10, 1.0).is_none());
        assert!(normalize(&model, "battery", 0, 1.0).is_none());
    }
}
