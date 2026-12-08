use std::sync::Arc;

use domain::{Id, events::DomainEvent};
use module_kit::events::{EventHandler, EventHandlerError};
use waste_domain::bin_state::{BinState, BinStateReader, BinStateWriter};

/// Marks the bins a finished collection tour completed as emptied at the tour's finish time.
pub struct BinsEmptied {
    reader: Arc<dyn BinStateReader>,
    writer: Arc<dyn BinStateWriter>,
}

impl BinsEmptied {
    pub fn new(reader: Arc<dyn BinStateReader>, writer: Arc<dyn BinStateWriter>) -> Self {
        Self { reader, writer }
    }
}

#[async_trait::async_trait]
impl EventHandler for BinsEmptied {
    fn name(&self) -> &str {
        "waste_bins_emptied"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<Vec<DomainEvent>, EventHandlerError> {
        let DomainEvent::OperationPlanFinished {
            module,
            finished_at,
            outcomes,
            ..
        } = event
        else {
            return Ok(vec![]);
        };
        if module.as_str() != crate::KEY {
            return Ok(vec![]);
        }
        for outcome in outcomes.iter().filter(|o| o.completed) {
            let id = Id::new(outcome.stop.value());
            let result = async {
                let mut state = self
                    .reader
                    .by_ids(&[id])
                    .await?
                    .into_iter()
                    .next()
                    .unwrap_or_else(|| BinState::empty(id));
                state.mark_emptied(*finished_at);
                self.writer.save_emptied(&state).await
            }
            .await;
            if let Err(error) = result {
                tracing::warn!(%error, bin.id = %id, "skipping emptied update");
            }
        }
        Ok(vec![])
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use bins_domain::bin::Bin;
    use chrono::{DateTime, TimeZone, Utc};
    use domain::{
        RepositoryError,
        planning::{StopOutcome, StopRef},
    };

    use super::*;

    #[derive(Default)]
    struct Store {
        states: Mutex<Vec<BinState>>,
        failing: Vec<Id<Bin>>,
    }

    impl Store {
        fn emptied(&self, id: Id<Bin>) -> Option<DateTime<Utc>> {
            self.states
                .lock()
                .unwrap()
                .iter()
                .find(|s| s.bin_id == id)
                .and_then(BinState::last_emptied_at)
        }
    }

    #[async_trait::async_trait]
    impl BinStateReader for Store {
        async fn by_ids(&self, ids: &[Id<Bin>]) -> Result<Vec<BinState>, RepositoryError> {
            Ok(self
                .states
                .lock()
                .unwrap()
                .iter()
                .filter(|s| ids.contains(&s.bin_id))
                .cloned()
                .collect())
        }
    }

    #[async_trait::async_trait]
    impl BinStateWriter for Store {
        async fn save_fill_level(&self, _state: &BinState) -> Result<(), RepositoryError> {
            panic!("the handler must not write the fill level");
        }
        async fn save_emptied(&self, state: &BinState) -> Result<(), RepositoryError> {
            if self.failing.contains(&state.bin_id) {
                return Err(RepositoryError::ForeignKeyViolation("bin is gone".into()));
            }
            let mut states = self.states.lock().unwrap();
            states.retain(|s| s.bin_id != state.bin_id);
            states.push(state.clone());
            Ok(())
        }
    }

    fn finished(module: &str, at: DateTime<Utc>, outcomes: Vec<(Id<Bin>, bool)>) -> DomainEvent {
        DomainEvent::OperationPlanFinished {
            plan_id: Id::new_v7(),
            module: domain::module::ModuleKey::new(module).unwrap(),
            stops: vec![],
            finished_at: at,
            outcomes: outcomes
                .into_iter()
                .map(|(id, completed)| StopOutcome {
                    stop: StopRef::new(id.value()),
                    completed,
                    amount: None,
                })
                .collect(),
        }
    }

    fn handler(store: Store) -> (BinsEmptied, Arc<Store>) {
        let store = Arc::new(store);
        (BinsEmptied::new(store.clone(), store.clone()), store)
    }

    fn at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 2, 12, 0, 0).unwrap()
    }

    #[tokio::test]
    async fn only_completed_stops_are_emptied_at_the_finish_time() {
        let (a, b) = (Id::new_v7(), Id::new_v7());
        let (handler, store) = handler(Store::default());
        handler
            .handle(&finished("waste", at(), vec![(a, true), (b, false)]))
            .await
            .unwrap();
        assert_eq!(store.emptied(a), Some(at()));
        assert_eq!(store.emptied(b), None);
    }

    #[tokio::test]
    async fn an_existing_state_keeps_its_reading() {
        let a = Id::new_v7();
        let mut state = BinState::empty(a);
        state.record_fill_level(
            10.0,
            bins_domain::values::BinDepth::new(100).unwrap(),
            at() - chrono::Duration::hours(1),
        );
        let (handler, store) = handler(Store {
            states: Mutex::new(vec![state]),
            ..Store::default()
        });
        handler
            .handle(&finished("waste", at(), vec![(a, true)]))
            .await
            .unwrap();
        let states = store.states.lock().unwrap();
        assert_eq!(states[0].last_emptied_at(), Some(at()));
        assert!(states[0].fill().is_some());
    }

    #[tokio::test]
    async fn a_plan_of_another_module_is_ignored() {
        let a = Id::new_v7();
        let (handler, store) = handler(Store::default());
        handler
            .handle(&finished("irrigation", at(), vec![(a, true)]))
            .await
            .unwrap();
        assert_eq!(store.emptied(a), None);
    }

    #[tokio::test]
    async fn a_failing_bin_does_not_stop_the_others() {
        let (ghost, b) = (Id::new_v7(), Id::new_v7());
        let (handler, store) = handler(Store {
            failing: vec![ghost],
            ..Store::default()
        });
        handler
            .handle(&finished("waste", at(), vec![(ghost, true), (b, true)]))
            .await
            .unwrap();
        assert_eq!(store.emptied(b), Some(at()));
    }
}
