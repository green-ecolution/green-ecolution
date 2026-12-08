use std::sync::Arc;

use bins_domain::{is_bin, port::BinDirectory};
use chrono::Utc;
use domain::{Id, events::DomainEvent, sensor_model::SensorAbilityUnit};
use module_kit::events::{EventHandler, EventHandlerError};
use waste_domain::{
    bin_state::{BinState, BinStateReader, BinStateWriter},
    sensor::DISTANCE,
};

/// Records a bin's fill level from the distance reading of the sensor attached to it.
/// Runs whatever waste's switch says, so the state is current once it is switched on.
pub struct FillLevelFromSensor {
    bins: Arc<dyn BinDirectory>,
    reader: Arc<dyn BinStateReader>,
    writer: Arc<dyn BinStateWriter>,
}

impl FillLevelFromSensor {
    pub fn new(
        bins: Arc<dyn BinDirectory>,
        reader: Arc<dyn BinStateReader>,
        writer: Arc<dyn BinStateWriter>,
    ) -> Self {
        Self {
            bins,
            reader,
            writer,
        }
    }
}

#[async_trait::async_trait]
impl EventHandler for FillLevelFromSensor {
    fn name(&self) -> &str {
        "waste_fill_level"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        let DomainEvent::SensorDataReceived(payload) = event else {
            return Ok(vec![]);
        };
        let Some(target) = payload.target.as_ref().filter(|t| is_bin(t)) else {
            return Ok(vec![]);
        };
        let Some(reading) = payload
            .readings_of(DISTANCE)
            .find(|m| m.unit == SensorAbilityUnit::Centimeter)
        else {
            return Ok(vec![]);
        };
        let id = Id::new(target.id);
        let Some(bin) = self.bins.by_ids(&[id]).await?.into_iter().next() else {
            return Ok(vec![]);
        };
        let mut state = self
            .reader
            .by_ids(&[id])
            .await?
            .into_iter()
            .next()
            .unwrap_or_else(|| BinState::empty(id));
        // The payload carries no timestamp and the handler runs right after ingest.
        if state.record_fill_level(reading.value, bin.depth, Utc::now()) {
            self.writer.save_fill_level(&state).await?;
        }
        Ok(vec![])
    }
}
