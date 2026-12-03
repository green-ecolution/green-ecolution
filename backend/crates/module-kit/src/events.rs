pub use domain::event_bus::{EventHandler, EventHandlerError};

use domain::{event_bus::EventBus, events::DomainEvent};

pub struct NoopEventBus;

#[async_trait::async_trait]
impl EventBus for NoopEventBus {
    async fn publish(&self, _event: DomainEvent) {}
}
