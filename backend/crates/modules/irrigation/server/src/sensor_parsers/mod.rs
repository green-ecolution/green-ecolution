//! Parsers for the soil sensors whose readings irrigation evaluates.

mod eco_drizzler;
mod ges_1000;
mod payload;

use std::sync::Arc;

use serde_json::Value;
use server::service::sensor_parsers::{PayloadError, SensorPayloadParser};

pub use eco_drizzler::EcoDrizzlerParser;
pub use ges_1000::Ges1000Parser;

pub fn all() -> Vec<Arc<dyn SensorPayloadParser>> {
    vec![Arc::new(EcoDrizzlerParser), Arc::new(Ges1000Parser)]
}

fn pick_string(v: &Value, key: &str) -> Result<String, PayloadError> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| PayloadError(format!("missing string field {key}")))
}

fn pick_f64(v: &Value, key: &str) -> Result<f64, PayloadError> {
    v.get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| PayloadError(format!("missing numeric field {key}")))
}

#[cfg(test)]
pub(crate) mod test_support {
    use domain::{
        Id,
        sensor::repository::NormalizedValue,
        sensor_model::{
            AbilityKey, SensorAbility, SensorAbilityUnit, SensorModel, SensorModelAbility,
            SensorModelName,
        },
    };

    pub fn model(name: &str, abilities: &[(&str, SensorAbilityUnit, i32)]) -> SensorModel {
        SensorModel {
            id: Id::new_v7(),
            name: SensorModelName::new(name).unwrap(),
            description: None,
            abilities: abilities
                .iter()
                .map(|&(key, unit, depth_cm)| SensorModelAbility {
                    id: uuid::Uuid::now_v7(),
                    ability: SensorAbility {
                        id: uuid::Uuid::now_v7(),
                        key: AbilityKey::new(key).unwrap(),
                        unit,
                    },
                    depth_cm,
                })
                .collect(),
        }
    }

    /// `(ability, depth, value)` of every normalized value, in order.
    pub fn decoded(model: &SensorModel, values: &[NormalizedValue]) -> Vec<(String, i32, f64)> {
        values
            .iter()
            .map(|v| {
                let a = model.model_ability_by_id(v.model_ability_id).unwrap();
                (
                    a.ability.key.to_string(),
                    a.depth_cm,
                    v.value.to_string().parse().unwrap(),
                )
            })
            .collect()
    }
}
