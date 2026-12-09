//! Events the trees module publishes about its own objects. They travel the
//! core bus wrapped in `DomainEvent::Module`.

use domain::{
    Id,
    events::{DomainEvent, ModuleEvent},
};

use crate::{key, tree::Tree};

/// A tree's coordinate changed.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeRelocated {
    pub tree_id: Id<Tree>,
}

impl TreeRelocated {
    pub fn into_domain(self) -> DomainEvent {
        DomainEvent::Module(ModuleEvent::new(key(), self))
    }

    /// The relocation inside `event`, if it is one.
    pub fn from_domain(event: &DomainEvent) -> Option<&TreeRelocated> {
        match event {
            DomainEvent::Module(inner) => inner.downcast_ref(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_the_core_bus_type() {
        let tree_id = Id::new_v7();
        let event = TreeRelocated { tree_id }.into_domain();
        assert_eq!(
            TreeRelocated::from_domain(&event),
            Some(&TreeRelocated { tree_id })
        );
        let core = DomainEvent::OrganizationDeleted {
            organization_id: Id::new_v7(),
        };
        assert!(TreeRelocated::from_domain(&core).is_none());
    }
}
