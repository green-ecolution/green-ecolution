use std::sync::Arc;

use domain::{Id, RepositoryError, events::DomainEvent};
use irrigation_domain::tree::{TreeReader, TreeWriter};

use crate::targets::is_tree;
use module_kit::events::{EventHandler, EventHandlerError};

/// A tree without a sensor shows no measured status.
pub struct SensorLifecycle {
    trees: Arc<dyn TreeReader>,
    tree_writer: Arc<dyn TreeWriter>,
}

impl SensorLifecycle {
    pub fn new(trees: Arc<dyn TreeReader>, tree_writer: Arc<dyn TreeWriter>) -> Self {
        Self { trees, tree_writer }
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
        let mut tree = match self.trees.by_id(Id::new(target.id)).await {
            Ok(tree) => tree,
            Err(RepositoryError::NotFound) => return Ok(vec![]),
            Err(e) => return Err(e.into()),
        };
        let events = tree.forget_watering_status();
        if events.is_empty() {
            return Ok(vec![]);
        }
        self.tree_writer.save(&tree).await?;
        Ok(events)
    }
}
