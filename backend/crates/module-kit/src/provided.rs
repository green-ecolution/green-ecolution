//! Typed ports an inventory module hands to the task modules built on it.

use std::{
    any::{Any, TypeId},
    collections::HashMap,
    sync::Arc,
};

#[derive(Clone, Default)]
pub struct ProvidedPorts {
    ports: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
}

impl ProvidedPorts {
    /// Keyed by the trait object type, so `Arc<dyn A>` and `Arc<dyn B>` never
    /// collide; a second port of the same type replaces the first.
    pub fn insert<P: ?Sized + Send + Sync + 'static>(&mut self, port: Arc<P>) {
        self.ports.insert(TypeId::of::<Arc<P>>(), Arc::new(port));
    }

    pub fn get<P: ?Sized + Send + Sync + 'static>(&self) -> Option<Arc<P>> {
        self.ports
            .get(&TypeId::of::<Arc<P>>())
            .and_then(|entry| entry.downcast_ref::<Arc<P>>())
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    trait Alpha: Send + Sync {
        fn name(&self) -> &'static str;
    }
    trait Beta: Send + Sync {}

    struct Impl;
    impl Alpha for Impl {
        fn name(&self) -> &'static str {
            "alpha"
        }
    }
    impl Beta for Impl {}

    #[test]
    fn a_port_comes_back_as_the_same_arc() {
        let port: Arc<dyn Alpha> = Arc::new(Impl);
        let mut ports = ProvidedPorts::default();
        ports.insert(port.clone());

        let got = ports.get::<dyn Alpha>().unwrap();

        assert!(Arc::ptr_eq(&port, &got));
        assert_eq!(got.name(), "alpha");
    }

    #[test]
    fn an_unknown_port_is_none() {
        assert!(ProvidedPorts::default().get::<dyn Alpha>().is_none());
    }

    #[test]
    fn two_traits_do_not_collide() {
        let mut ports = ProvidedPorts::default();
        ports.insert::<dyn Alpha>(Arc::new(Impl));

        assert!(ports.get::<dyn Beta>().is_none());
        ports.insert::<dyn Beta>(Arc::new(Impl));
        assert!(ports.get::<dyn Alpha>().is_some());
        assert!(ports.get::<dyn Beta>().is_some());
    }
}
