use std::sync::Arc;

use domain::{Id, events::DomainEvent};
use irrigation_domain::tree_state::{TreeStateReader, TreeStateWriter};
use module_kit::events::{EventHandler, EventHandlerError};
use trees_domain::is_tree;

/// A tree without a sensor shows no measured status.
pub struct SensorLifecycle {
    states: Arc<dyn TreeStateReader>,
    state_writer: Arc<dyn TreeStateWriter>,
}

impl SensorLifecycle {
    pub fn new(states: Arc<dyn TreeStateReader>, state_writer: Arc<dyn TreeStateWriter>) -> Self {
        Self {
            states,
            state_writer,
        }
    }
}

#[async_trait::async_trait]
impl EventHandler for SensorLifecycle {
    fn name(&self) -> &str {
        "irrigation_sensor_lifecycle"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        let DomainEvent::SensorDetached { target, .. } = event else {
            return Ok(vec![]);
        };
        if !is_tree(target) {
            return Ok(vec![]);
        }
        let Some(mut state) = self.states.by_ids(&[Id::new(target.id)]).await?.pop() else {
            return Ok(vec![]);
        };
        let events = state.forget_watering_status();
        if events.is_empty() {
            return Ok(vec![]);
        }
        self.state_writer.save_status(&state).await?;
        Ok(events)
    }
}
