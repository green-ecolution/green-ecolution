//! Parsers that modules contribute for their own sensor models. The MQTT
//! ingestor only unwraps the envelope; decoding the body is up to the parser
//! registered for the sensor's model.

use std::{collections::BTreeMap, sync::Arc};

pub(crate) use module_kit::sensor_parsers::SensorPayloadParser;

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
    use domain::sensor::SensorId;
    use domain::sensor_model::SensorModel;
    use module_kit::sensor_parsers::{PayloadError, ReadingIngest};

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
}
