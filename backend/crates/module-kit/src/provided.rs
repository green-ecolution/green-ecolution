//! Typed ports an inventory module hands to the task modules built on it.

use std::{
    any::{Any, TypeId},
    collections::HashMap,
    sync::Arc,
};

use domain::module::ModuleKey;

type AnyPort = Arc<dyn Any + Send + Sync>;
type Factory = Arc<dyn Fn(&ModuleKey) -> AnyPort + Send + Sync>;

#[derive(Clone)]
enum Entry {
    Shared(AnyPort),
    PerConsumer(Factory),
}

#[derive(Clone, Default)]
pub struct ProvidedPorts {
    ports: HashMap<TypeId, Entry>,
}

impl ProvidedPorts {
    /// Keyed by the trait object type, so `Arc<dyn A>` and `Arc<dyn B>` never
    /// collide; a second port of the same type replaces the first.
    pub fn insert<P: ?Sized + Send + Sync + 'static>(&mut self, port: Arc<P>) {
        self.ports
            .insert(TypeId::of::<Arc<P>>(), Entry::Shared(Arc::new(port)));
    }

    /// A port made per task, so it knows which task commands through it.
    pub fn insert_for<P: ?Sized + Send + Sync + 'static>(
        &mut self,
        factory: impl Fn(&ModuleKey) -> Arc<P> + Send + Sync + 'static,
    ) {
        let factory: Factory = Arc::new(move |consumer| Arc::new(factory(consumer)) as AnyPort);
        self.ports
            .insert(TypeId::of::<Arc<P>>(), Entry::PerConsumer(factory));
    }

    /// The ports as `consumer` sees them: every per-consumer port made for it.
    pub fn bound_to(&self, consumer: &ModuleKey) -> Self {
        let ports = self
            .ports
            .iter()
            .map(|(id, entry)| {
                let shared = match entry {
                    Entry::Shared(port) => port.clone(),
                    Entry::PerConsumer(factory) => factory(consumer),
                };
                (*id, Entry::Shared(shared))
            })
            .collect();
        Self { ports }
    }

    /// A per-consumer port only after `bound_to`.
    pub fn get<P: ?Sized + Send + Sync + 'static>(&self) -> Option<Arc<P>> {
        match self.ports.get(&TypeId::of::<Arc<P>>())? {
            Entry::Shared(port) => port.downcast_ref::<Arc<P>>().cloned(),
            Entry::PerConsumer(_) => None,
        }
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

    trait Bound: Send + Sync {
        fn consumer(&self) -> &ModuleKey;
    }

    struct BoundImpl(ModuleKey);
    impl Bound for BoundImpl {
        fn consumer(&self) -> &ModuleKey {
            &self.0
        }
    }

    fn key(name: &str) -> ModuleKey {
        ModuleKey::new(name).unwrap()
    }

    #[test]
    fn each_consumer_gets_a_port_bound_to_its_own_key() {
        let mut ports = ProvidedPorts::default();
        ports.insert_for::<dyn Bound>(|consumer| Arc::new(BoundImpl(consumer.clone())));

        let chore = ports.bound_to(&key("chore")).get::<dyn Bound>().unwrap();
        let audit = ports.bound_to(&key("audit")).get::<dyn Bound>().unwrap();

        assert_eq!(chore.consumer(), &key("chore"));
        assert_eq!(audit.consumer(), &key("audit"));
    }

    #[test]
    fn a_per_consumer_port_is_none_before_it_is_bound() {
        let mut ports = ProvidedPorts::default();
        ports.insert_for::<dyn Bound>(|consumer| Arc::new(BoundImpl(consumer.clone())));

        assert!(ports.get::<dyn Bound>().is_none());
    }

    #[test]
    fn binding_keeps_a_shared_port() {
        let port: Arc<dyn Alpha> = Arc::new(Impl);
        let mut ports = ProvidedPorts::default();
        ports.insert(port.clone());

        let got = ports.bound_to(&key("chore")).get::<dyn Alpha>().unwrap();

        assert!(Arc::ptr_eq(&port, &got));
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
