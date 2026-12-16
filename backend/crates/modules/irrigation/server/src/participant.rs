use std::sync::Arc;

use async_trait::async_trait;
use domain::{Id, event_bus::EventBus, target::TargetRef};
use irrigation_domain::{
    cluster::TreeCluster,
    events::IrrigationEvent,
    tree_state::{TreeState, TreeStateReader, TreeStateWriter},
};
use module_kit::{
    error::ServiceError,
    lifecycle::{NothingToFinish, ObjectChange, ObjectParticipant, Participation, PreparedChange},
};

use crate::error::IrrigationError;

/// Keeps clusters consistent when the trees inventory deletes or transfers a tree.
///
/// While irrigation is active a clustered tree may not leave its organization
/// alone. While it is off nobody can be asked, so the tree leaves its cluster.
pub struct TreeMembership {
    states: Arc<dyn TreeStateReader>,
    state_writer: Arc<dyn TreeStateWriter>,
    event_bus: Arc<dyn EventBus>,
}

impl TreeMembership {
    pub fn new(
        states: Arc<dyn TreeStateReader>,
        state_writer: Arc<dyn TreeStateWriter>,
        event_bus: Arc<dyn EventBus>,
    ) -> Self {
        Self {
            states,
            state_writer,
            event_bus,
        }
    }

    async fn state(&self, target: &TargetRef) -> Result<Option<TreeState>, ServiceError> {
        Ok(self.states.by_ids(&[Id::new(target.id)]).await?.pop())
    }
}

#[async_trait]
impl ObjectParticipant for TreeMembership {
    async fn check(&self, target: &TargetRef, change: &ObjectChange) -> Result<(), ServiceError> {
        if let ObjectChange::Transfer { .. } = change {
            let clustered = self
                .state(target)
                .await?
                .is_some_and(|s| s.cluster_id().is_some());
            if clustered {
                return Err(IrrigationError::TreeInCluster.into());
            }
        }
        Ok(())
    }

    async fn prepare(
        &self,
        target: &TargetRef,
        change: &ObjectChange,
        how: Participation,
    ) -> Result<Box<dyn PreparedChange>, ServiceError> {
        let Some(state) = self.state(target).await? else {
            return Ok(Box::new(NothingToFinish));
        };
        let Some(cluster) = state.cluster_id() else {
            return Ok(Box::new(NothingToFinish));
        };
        let prepared: Box<dyn PreparedChange> = match change {
            ObjectChange::Delete => Box::new(Recompute {
                cluster,
                event_bus: self.event_bus.clone(),
            }),
            ObjectChange::Transfer { .. } if !how.active && !how.initiated_by_self => {
                Box::new(Detach {
                    state,
                    cluster,
                    state_writer: self.state_writer.clone(),
                    event_bus: self.event_bus.clone(),
                })
            }
            ObjectChange::Transfer { .. } => Box::new(NothingToFinish),
        };
        Ok(prepared)
    }
}

/// The state row went with the tree; the cluster's centroid, region,
/// boundary and status still count it.
struct Recompute {
    cluster: Id<TreeCluster>,
    event_bus: Arc<dyn EventBus>,
}

#[async_trait]
impl PreparedChange for Recompute {
    async fn finish(self: Box<Self>) -> Result<(), ServiceError> {
        self.event_bus
            .publish(
                IrrigationEvent::ClusterTreesChanged {
                    cluster_id: self.cluster,
                }
                .into_domain(),
            )
            .await;
        Ok(())
    }
}

struct Detach {
    state: TreeState,
    cluster: Id<TreeCluster>,
    state_writer: Arc<dyn TreeStateWriter>,
    event_bus: Arc<dyn EventBus>,
}

#[async_trait]
impl PreparedChange for Detach {
    async fn finish(self: Box<Self>) -> Result<(), ServiceError> {
        let mut state = self.state;
        if self
            .state_writer
            .leave_cluster(state.tree_id, self.cluster)
            .await?
        {
            self.event_bus
                .publish_all(state.move_to_cluster(None))
                .await;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use domain::events::DomainEvent;
    use irrigation_domain::{tree_state::TreeStateSnapshot, watering_status::WateringStatus};
    use trees_domain::tree::Tree;

    use super::*;

    #[derive(Default)]
    struct Store {
        states: Mutex<Vec<TreeState>>,
        published: Mutex<Vec<DomainEvent>>,
    }

    #[async_trait]
    impl TreeStateReader for Store {
        async fn by_ids(
            &self,
            ids: &[Id<Tree>],
        ) -> Result<Vec<TreeState>, domain::RepositoryError> {
            Ok(self
                .states
                .lock()
                .unwrap()
                .iter()
                .filter(|s| ids.contains(&s.tree_id))
                .cloned()
                .collect())
        }
        async fn by_cluster(
            &self,
            _cluster: Id<TreeCluster>,
        ) -> Result<Vec<TreeState>, domain::RepositoryError> {
            unimplemented!()
        }
    }

    #[async_trait]
    impl TreeStateWriter for Store {
        async fn save_status(&self, _state: &TreeState) -> Result<(), domain::RepositoryError> {
            unimplemented!()
        }
        async fn leave_cluster(
            &self,
            tree: Id<Tree>,
            cluster: Id<TreeCluster>,
        ) -> Result<bool, domain::RepositoryError> {
            let mut states = self.states.lock().unwrap();
            let Some(state) = states
                .iter_mut()
                .find(|s| s.tree_id == tree && s.cluster_id() == Some(cluster))
            else {
                return Ok(false);
            };
            state.move_to_cluster(None);
            Ok(true)
        }
    }

    #[async_trait]
    impl EventBus for Store {
        async fn publish(&self, event: DomainEvent) {
            self.published.lock().unwrap().push(event);
        }
    }

    fn clustered(store: &Store) -> (TargetRef, Id<TreeCluster>) {
        let tree = Id::new_v7();
        let cluster = Id::new_v7();
        store
            .states
            .lock()
            .unwrap()
            .push(TreeState::reconstitute(TreeStateSnapshot {
                tree_id: tree.value(),
                cluster_id: Some(cluster.value()),
                watering_status: WateringStatus::Good,
                last_watered: None,
            }));
        (trees_domain::tree_target(tree), cluster)
    }

    fn participant(store: &Arc<Store>) -> TreeMembership {
        TreeMembership::new(store.clone(), store.clone(), store.clone())
    }

    async fn run(store: &Arc<Store>, target: &TargetRef, change: ObjectChange, how: Participation) {
        participant(store)
            .prepare(target, &change, how)
            .await
            .unwrap()
            .finish()
            .await
            .unwrap();
    }

    fn cluster_of(store: &Store, target: &TargetRef) -> Option<Id<TreeCluster>> {
        store
            .states
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.tree_id.value() == target.id)
            .and_then(TreeState::cluster_id)
    }

    const ACTIVE: Participation = Participation {
        active: true,
        initiated_by_self: false,
    };
    const INACTIVE: Participation = Participation {
        active: false,
        initiated_by_self: false,
    };

    #[tokio::test]
    async fn a_clustered_tree_may_not_be_transferred() {
        let store = Arc::new(Store::default());
        let (target, _) = clustered(&store);
        let err = participant(&store)
            .check(&target, &ObjectChange::Transfer { to: Id::new_v7() })
            .await
            .unwrap_err();
        assert_eq!(err.code(), "irrigation.tree.in_cluster");
    }

    #[tokio::test]
    async fn a_tree_without_cluster_may_be_transferred_and_deleted() {
        let store = Arc::new(Store::default());
        let target = trees_domain::tree_target(Id::new_v7());
        let p = participant(&store);
        p.check(&target, &ObjectChange::Transfer { to: Id::new_v7() })
            .await
            .unwrap();
        p.check(&target, &ObjectChange::Delete).await.unwrap();
    }

    #[tokio::test]
    async fn deleting_a_clustered_tree_recomputes_its_cluster() {
        let store = Arc::new(Store::default());
        let (target, cluster) = clustered(&store);
        participant(&store)
            .check(&target, &ObjectChange::Delete)
            .await
            .unwrap();
        run(&store, &target, ObjectChange::Delete, ACTIVE).await;
        let published = store.published.lock().unwrap();
        assert!(matches!(
            IrrigationEvent::from_domain(&published[0]),
            Some(IrrigationEvent::ClusterTreesChanged { cluster_id }) if *cluster_id == cluster
        ));
    }

    #[tokio::test]
    async fn a_transfer_while_inactive_detaches_the_tree() {
        let store = Arc::new(Store::default());
        let (target, cluster) = clustered(&store);
        run(
            &store,
            &target,
            ObjectChange::Transfer { to: Id::new_v7() },
            INACTIVE,
        )
        .await;
        assert_eq!(cluster_of(&store, &target), None);
        let published = store.published.lock().unwrap();
        assert!(matches!(
            IrrigationEvent::from_domain(&published[0]),
            Some(IrrigationEvent::TreeMovedBetweenClusters { from, to: None, .. }) if *from == Some(cluster)
        ));
    }

    #[tokio::test]
    async fn a_detach_leaves_a_tree_that_joined_another_cluster_meanwhile_alone() {
        let store = Arc::new(Store::default());
        let (target, _) = clustered(&store);
        let prepared = participant(&store)
            .prepare(
                &target,
                &ObjectChange::Transfer { to: Id::new_v7() },
                INACTIVE,
            )
            .await
            .unwrap();
        let other = Id::new_v7();
        store.states.lock().unwrap()[0].move_to_cluster(Some(other));

        prepared.finish().await.unwrap();

        assert_eq!(cluster_of(&store, &target), Some(other));
        assert!(store.published.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_transfer_by_the_cluster_keeps_the_tree_in_it() {
        let store = Arc::new(Store::default());
        let (target, cluster) = clustered(&store);
        let own = Participation {
            active: true,
            initiated_by_self: true,
        };
        run(
            &store,
            &target,
            ObjectChange::Transfer { to: Id::new_v7() },
            own,
        )
        .await;
        assert_eq!(cluster_of(&store, &target), Some(cluster));
        assert!(store.published.lock().unwrap().is_empty());
    }
}
