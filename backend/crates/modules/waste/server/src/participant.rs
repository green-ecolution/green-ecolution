use std::sync::Arc;

use async_trait::async_trait;
use domain::{planning::StopRef, target::TargetRef};
use module_kit::{
    error::ServiceError,
    lifecycle::{NothingToFinish, ObjectChange, ObjectParticipant, Participation, PreparedChange},
    ports::PlanPort,
};

/// Keeps collection tours free of deleted bins, whether waste is switched on or not.
///
/// The stop goes before the bin, as it did when waste owned bins: a failed
/// removal refuses the delete instead of leaving a tour with a stop nobody can resolve.
pub struct BinStops {
    plans: Arc<dyn PlanPort>,
}

impl BinStops {
    pub fn new(plans: Arc<dyn PlanPort>) -> Self {
        Self { plans }
    }
}

#[async_trait]
impl ObjectParticipant for BinStops {
    async fn prepare(
        &self,
        target: &TargetRef,
        change: &ObjectChange,
        _how: Participation,
    ) -> Result<Box<dyn PreparedChange>, ServiceError> {
        if let ObjectChange::Delete = change {
            self.plans
                .remove_stop(&crate::key(), StopRef::new(target.id))
                .await?;
        }
        Ok(Box::new(NothingToFinish))
    }
}

#[cfg(test)]
mod tests {
    use domain::Id;
    use module_kit::fakes::FakePlans;

    use super::*;

    async fn run(change: ObjectChange, active: bool) -> (TargetRef, Arc<FakePlans>) {
        let plans = Arc::new(FakePlans::default());
        let participant = BinStops::new(plans.clone());
        let target = bins_domain::bin_target(Id::new_v7());
        participant
            .prepare(
                &target,
                &change,
                Participation {
                    active,
                    initiated_by_self: false,
                },
            )
            .await
            .unwrap()
            .finish()
            .await
            .unwrap();
        (target, plans)
    }

    #[tokio::test]
    async fn deleting_removes_the_stop_while_active() {
        let (target, plans) = run(ObjectChange::Delete, true).await;
        assert_eq!(plans.calls(), vec![(crate::key(), StopRef::new(target.id))]);
    }

    #[tokio::test]
    async fn deleting_removes_the_stop_while_inactive() {
        let (target, plans) = run(ObjectChange::Delete, false).await;
        assert_eq!(plans.calls(), vec![(crate::key(), StopRef::new(target.id))]);
    }

    #[tokio::test]
    async fn a_transfer_leaves_the_plans_alone() {
        let (_, plans) = run(ObjectChange::Transfer { to: Id::new_v7() }, true).await;
        assert!(plans.calls().is_empty());
    }
}
