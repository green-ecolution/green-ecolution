//! Parsers that modules contribute for their own sensor models. The MQTT
//! ingestor only unwraps the envelope; decoding the body is up to the parser
//! registered for the sensor's model.

use std::{collections::BTreeMap, sync::Arc};

use domain::{
    sensor::{SensorId, repository::NormalizedValue},
    sensor_model::SensorModel,
};
use rust_decimal::Decimal;

use crate::service::sensor_service::ReadingIngest;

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

#[derive(Debug, thiserror::Error)]
#[error("sensor model {0} has more than one parser")]
pub struct DuplicateParser(pub String);

pub struct SensorParserRegistry {
    parsers: BTreeMap<&'static str, Arc<dyn SensorPayloadParser>>,
}

impl SensorParserRegistry {
    pub fn new(parsers: Vec<Arc<dyn SensorPayloadParser>>) -> Result<Self, DuplicateParser> {
        let mut map = BTreeMap::new();
        for parser in parsers {
            let name = parser.model_name();
            if map.insert(name, parser).is_some() {
                return Err(DuplicateParser(name.to_string()));
            }
        }
        Ok(Self { parsers: map })
    }

    pub fn empty() -> Self {
        Self {
            parsers: BTreeMap::new(),
        }
    }

    pub fn get(&self, model_name: &str) -> Option<&Arc<dyn SensorPayloadParser>> {
        self.parsers.get(model_name)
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

    struct Named(&'static str);
    impl SensorPayloadParser for Named {
        fn model_name(&self) -> &'static str {
            self.0
        }
        fn parse(
            &self,
            _: &SensorModel,
            _: &serde_json::Value,
            _: SensorId,
        ) -> Result<ReadingIngest, PayloadError> {
            Err(PayloadError("unused".into()))
        }
    }

    #[test]
    fn a_module_parser_is_found_by_model_name() {
        let registry = SensorParserRegistry::new(vec![Arc::new(Named("Level-1"))]).unwrap();
        assert!(registry.get("Level-1").is_some());
        assert!(registry.get("Level-2").is_none());
    }

    #[test]
    fn two_parsers_for_one_model_are_refused() {
        let err = SensorParserRegistry::new(vec![Arc::new(Named("X")), Arc::new(Named("X"))])
            .err()
            .expect("duplicate must fail");
        assert_eq!(err.0, "X");
    }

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
