use std::sync::Arc;

use chrono::{DateTime, Utc};
use domain::{
    Id,
    authorization::Visibility,
    events::DomainEvent,
    organization::Organization,
    planning::StopRef,
    sensor::{SensorId, data::SeriesBucket},
    shared::{
        coordinates::Coordinate,
        pagination::{Pagination, SearchPage},
    },
};
use irrigation_domain::{
    cluster::{
        ClusterBoundaryView, ClusterMarker, ClusterStatistics, SoilMoistureOverview, TreeCluster,
        TreeClusterDraft, TreeClusterReader, TreeClusterSearchQuery, TreeClusterUpdate,
        TreeClusterView, TreeClusterWriter, condition_series,
    },
    events::IrrigationEvent,
    tree::volumetric_thresholds,
    tree_state::{TreeStateReader, TreeStateWriter},
};
use trees_domain::{
    port::{RefusalKind, TreeCommandError, TreeCommands, TreeDirectory},
    tree::Tree,
};

use crate::{
    error::IrrigationError, infra::pg_tree_state::TreeSensors, states::states_of,
    targets::cluster_target,
};
use domain::event_bus::EventBus;
use module_kit::{
    error::{ModuleErrorKind, ServiceError},
    ports::{PlanPort, TargetLifecycle},
};

/// What the cluster service needs of trees: their master data from the
/// inventory, their state from irrigation's own table.
pub struct TreeAccess {
    pub directory: Arc<dyn TreeDirectory>,
    pub commands: Arc<dyn TreeCommands>,
    pub states: Arc<dyn TreeStateReader>,
    pub state_writer: Arc<dyn TreeStateWriter>,
    pub sensors: Arc<dyn TreeSensors>,
}

pub struct ClusterService {
    reader: Arc<dyn TreeClusterReader>,
    writer: Arc<dyn TreeClusterWriter>,
    trees: TreeAccess,
    event_bus: Arc<dyn EventBus>,
    targets: Arc<dyn TargetLifecycle>,
    plans: Arc<dyn PlanPort>,
}

impl ClusterService {
    pub fn new(
        reader: Arc<dyn TreeClusterReader>,
        writer: Arc<dyn TreeClusterWriter>,
        trees: TreeAccess,
        event_bus: Arc<dyn EventBus>,
        targets: Arc<dyn TargetLifecycle>,
        plans: Arc<dyn PlanPort>,
    ) -> Self {
        Self {
            reader,
            writer,
            trees,
            event_bus,
            targets,
            plans,
        }
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn search_view(
        &self,
        query: TreeClusterSearchQuery,
        pagination: Pagination,
    ) -> Result<SearchPage<TreeClusterView>, IrrigationError> {
        Ok(self.reader.view_search(query, pagination).await?)
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn view_markers(
        &self,
        visible: Visibility,
    ) -> Result<Vec<ClusterMarker>, IrrigationError> {
        Ok(self.reader.view_markers(visible).await?)
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn boundaries(
        &self,
        visible: Visibility,
    ) -> Result<Vec<ClusterBoundaryView>, IrrigationError> {
        Ok(self.reader.boundaries(visible).await?)
    }

    #[tracing::instrument(level = "debug", skip_all, fields(cluster.id = %id))]
    pub async fn by_id(&self, id: Id<TreeCluster>) -> Result<TreeCluster, IrrigationError> {
        Ok(self.reader.by_id(id).await?)
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn by_ids(
        &self,
        ids: &[Id<TreeCluster>],
    ) -> Result<Vec<TreeCluster>, IrrigationError> {
        Ok(self.reader.by_ids(ids).await?)
    }

    #[tracing::instrument(level = "debug", skip_all, fields(cluster.id = %id))]
    pub async fn view_by_id(
        &self,
        id: Id<TreeCluster>,
    ) -> Result<TreeClusterView, IrrigationError> {
        Ok(self.reader.view_by_id(id).await?)
    }

    /// Rejects a cluster whose tree membership crosses an organization
    /// boundary — every member tree must belong to the same org as the
    /// cluster itself.
    async fn ensure_trees_match_org(
        &self,
        tree_ids: &[Id<Tree>],
        org: Id<Organization>,
    ) -> Result<(), IrrigationError> {
        if tree_ids.is_empty() {
            return Ok(());
        }
        let trees = self.trees.directory.by_ids(tree_ids).await?;
        if trees.iter().any(|t| t.organization_id() != org) {
            return Err(IrrigationError::TreesVsCluster);
        }
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn create(&self, draft: TreeClusterDraft) -> Result<TreeCluster, IrrigationError> {
        self.ensure_trees_match_org(&draft.tree_ids, draft.organization_id)
            .await?;
        let source_events = self.source_cluster_events(&draft.tree_ids, None).await?;
        let cluster = self.writer.save_new(draft).await?;
        let mut events = vec![
            IrrigationEvent::ClusterTreesChanged {
                cluster_id: cluster.id,
            }
            .into_domain(),
        ];
        events.extend(source_events);
        self.event_bus.publish_all(events).await;
        Ok(cluster)
    }

    #[tracing::instrument(level = "debug", skip_all, fields(cluster.id = %id))]
    pub async fn replace(
        &self,
        id: Id<TreeCluster>,
        update: TreeClusterUpdate,
    ) -> Result<TreeCluster, IrrigationError> {
        let mut cluster = self.reader.by_id(id).await?;
        self.ensure_trees_match_org(&update.tree_ids, cluster.organization_id())
            .await?;
        let source_events = self
            .source_cluster_events(&update.tree_ids, Some(id))
            .await?;
        let mut events = cluster.replace_details(
            update.name,
            update.address,
            update.description,
            update.soil_condition,
            update.provenance,
        );
        events.extend(cluster.replace_trees(update.tree_ids));
        self.writer.save(&cluster).await?;
        events.extend(source_events);
        self.event_bus.publish_all(events).await;
        Ok(cluster)
    }

    /// Assigning trees to a cluster implicitly pulls them out of the cluster
    /// they currently belong to (the repo save moves their state).
    /// Those source clusters need a `ClusterTreesChanged` too, or their
    /// centroid, region, and watering status stay stale.
    async fn source_cluster_events(
        &self,
        tree_ids: &[Id<Tree>],
        target: Option<Id<TreeCluster>>,
    ) -> Result<Vec<DomainEvent>, IrrigationError> {
        if tree_ids.is_empty() {
            return Ok(Vec::new());
        }
        let states = self.trees.states.by_ids(tree_ids).await?;
        let sources: std::collections::HashSet<Id<TreeCluster>> = states
            .iter()
            .filter_map(|t| t.cluster_id())
            .filter(|cid| Some(*cid) != target)
            .collect();
        Ok(sources
            .into_iter()
            .map(|cluster_id| IrrigationEvent::ClusterTreesChanged { cluster_id }.into_domain())
            .collect())
    }

    /// The members leave with the cluster's row (the foreign key clears their
    /// cluster), so the delete is one write.
    #[tracing::instrument(level = "debug", skip_all, fields(cluster.id = %id))]
    pub async fn delete(&self, id: Id<TreeCluster>) -> Result<(), IrrigationError> {
        let events: Vec<DomainEvent> = self
            .trees
            .states
            .by_cluster(id)
            .await?
            .into_iter()
            .flat_map(|mut state| state.move_to_cluster(None))
            .collect();
        self.plans
            .remove_stop(&crate::key(), StopRef::new(id.value()))
            .await?;
        self.writer.delete(id).await?;
        self.event_bus.publish_all(events).await;
        self.targets.deleted(&cluster_target(id)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, fields(cluster.id = %id))]
    pub async fn archive(&self, id: Id<TreeCluster>) -> Result<(), IrrigationError> {
        Ok(self.writer.archive(id).await?)
    }

    /// Releases `JustWatered` on every cluster of `org` last watered before
    /// `cutoff` and returns how many were reset. Clusters keep advertising a
    /// fresh watering until this runs, so a cluster without sensor-backed
    /// trees would stay on `JustWatered` forever without it.
    ///
    /// A cluster that fails is logged and skipped — the sweep runs
    /// periodically, so the next pass retries it.
    #[tracing::instrument(level = "debug", skip_all, fields(%org, %cutoff))]
    pub async fn expire_just_watered(
        &self,
        org: Id<Organization>,
        cutoff: DateTime<Utc>,
    ) -> Result<usize, IrrigationError> {
        let clusters = self.reader.just_watered_before(org, cutoff).await?;
        let mut expired = 0;

        for mut cluster in clusters {
            match self.release_just_watered(&mut cluster).await {
                Ok(()) => expired += 1,
                Err(error) => {
                    tracing::warn!(%error, cluster.id = %cluster.id, "skipping just-watered expiry")
                }
            }
        }
        Ok(expired)
    }

    async fn release_just_watered(&self, cluster: &mut TreeCluster) -> Result<(), IrrigationError> {
        let mut states = states_of(self.trees.states.as_ref(), &cluster.tree_ids).await?;
        for state in states.iter_mut() {
            if state.expire_just_watered() {
                self.trees.state_writer.save_status(state).await?;
            }
        }

        let with_sensor = self.trees.sensors.sensor_ids(&cluster.tree_ids).await?;
        let statuses: Vec<_> = states
            .iter()
            .filter(|s| with_sensor.contains_key(&s.tree_id))
            .map(|t| t.watering_status())
            .collect();
        cluster.recalculate_watering_status(&statuses);
        self.writer.save_without_members(cluster).await?;
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn statistics(
        &self,
        visible: Visibility,
    ) -> Result<ClusterStatistics, IrrigationError> {
        Ok(self.reader.statistics(visible).await?)
    }

    /// Sensors attached to the trees of the cluster, ordered by id.
    #[tracing::instrument(level = "debug", skip_all, fields(cluster.id = %id))]
    pub async fn sensor_ids(&self, id: Id<TreeCluster>) -> Result<Vec<SensorId>, IrrigationError> {
        let tree_ids: Vec<Id<Tree>> = self
            .trees
            .states
            .by_cluster(id)
            .await?
            .into_iter()
            .map(|s| s.tree_id)
            .collect();
        let mut ids: Vec<SensorId> = self
            .trees
            .sensors
            .sensor_ids(&tree_ids)
            .await?
            .into_values()
            .collect();
        ids.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        Ok(ids)
    }

    #[tracing::instrument(level = "debug", skip_all, fields(cluster.id = %id))]
    pub async fn center_point(
        &self,
        id: Id<TreeCluster>,
    ) -> Result<Option<Coordinate>, IrrigationError> {
        Ok(self.reader.center_point(id).await?)
    }

    /// Thresholds are derived from the cluster's KA5 soil type; an unknown or
    /// unset soil yields an empty threshold list, not an error.
    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn soil_moisture_overview(
        &self,
        id: Id<TreeCluster>,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        bucket: SeriesBucket,
    ) -> Result<SoilMoistureOverview, IrrigationError> {
        let view = self.reader.view_by_id(id).await?;
        let series = self
            .reader
            .soil_moisture_series(id, from, to, bucket)
            .await?;
        let thresholds = view
            .soil_condition
            .map(|soil| {
                series
                    .iter()
                    .filter_map(|s| volumetric_thresholds(soil, s.depth_cm))
                    .collect()
            })
            .unwrap_or_default();
        let condition = view
            .soil_condition
            .map(|soil| condition_series(&series, soil))
            .unwrap_or_default();
        let watering_events = self.reader.watering_events(id).await?;
        Ok(SoilMoistureOverview {
            bucket,
            series,
            thresholds,
            condition,
            watering_events,
        })
    }

    /// Transfers its member trees with their sensors through the trees
    /// inventory, then the cluster itself, to `target`.
    ///
    /// The trees go first: the inventory asks every other task about every
    /// tree before it moves one, so a refusal leaves trees and cluster where
    /// they are. A storage error midway leaves the trees moved so far moved;
    /// accepted, as a retry completes it.
    #[tracing::instrument(level = "debug", skip_all, fields(cluster.id = %id))]
    pub async fn transfer(
        &self,
        id: Id<TreeCluster>,
        target: Id<Organization>,
    ) -> Result<(), IrrigationError> {
        let mut cluster = self.reader.by_id(id).await?;
        self.trees
            .commands
            .transfer(&cluster.tree_ids, target)
            .await
            .map_err(command_error)?;
        let events = cluster.transfer_to(target);
        let moved_cluster = async {
            self.writer.save_without_members(&cluster).await?;
            self.targets.transferred(&cluster_target(id), target).await
        };
        if let Err(e) = moved_cluster.await {
            tracing::error!(
                error = %e,
                cluster.id = %id,
                target.organization = %target,
                "cluster transfer incomplete: trees moved, cluster did not"
            );
            return Err(e.into());
        }
        self.event_bus.publish_all(events).await;
        Ok(())
    }
}

fn command_error(e: TreeCommandError) -> IrrigationError {
    match e {
        TreeCommandError::Repository(e) => e.into(),
        TreeCommandError::Refused {
            kind,
            code,
            message,
        } => IrrigationError::Core(ServiceError::Module {
            kind: match kind {
                RefusalKind::Conflict => ModuleErrorKind::Conflict,
                RefusalKind::Unprocessable => ModuleErrorKind::Unprocessable,
            },
            code,
            message,
        }),
    }
}

#[cfg(test)]
mod tests {
    use module_kit::{
        events::NoopEventBus,
        fakes::{FakePlans, FakeTargets, TargetCall},
    };

    use super::*;
    use crate::service::fakes::{Memory, cluster, member};

    #[derive(Default)]
    struct Published(std::sync::Mutex<Vec<DomainEvent>>);

    #[async_trait::async_trait]
    impl EventBus for Published {
        async fn publish(&self, event: DomainEvent) {
            self.0.lock().unwrap().push(event);
        }
    }

    struct Fixture {
        service: ClusterService,
        memory: Arc<Memory>,
        targets: Arc<FakeTargets>,
        cluster: Id<TreeCluster>,
        trees: [Id<Tree>; 2],
    }

    fn fixture() -> Fixture {
        fixture_with(Arc::new(NoopEventBus))
    }

    fn fixture_with(bus: Arc<dyn EventBus>) -> Fixture {
        let org = Id::new_v7();
        let id = Id::new_v7();
        let (a, b) = (member(id), member(id));
        let targets = Arc::new(FakeTargets::default());
        let memory = Arc::new(Memory::new(targets.clone()));
        memory
            .clusters
            .lock()
            .unwrap()
            .push(cluster(org, id, &[a.tree_id, b.tree_id]));
        memory.states.lock().unwrap().extend([a.clone(), b.clone()]);
        let service = ClusterService::new(
            memory.clone(),
            memory.clone(),
            memory.tree_access(),
            bus,
            targets.clone(),
            Arc::new(FakePlans::default()),
        );
        Fixture {
            service,
            memory,
            targets,
            cluster: id,
            trees: [a.tree_id, b.tree_id],
        }
    }

    #[tokio::test]
    async fn delete_hands_the_cluster_to_the_core_after_deleting_it() {
        let f = fixture();

        f.service.delete(f.cluster).await.unwrap();

        assert_eq!(f.memory.calls_at_write(), vec![0]);
        assert_eq!(
            f.targets.calls(),
            vec![TargetCall::Deleted(cluster_target(f.cluster))]
        );
    }

    #[tokio::test]
    async fn transfer_hands_the_cluster_to_the_core_and_its_trees_to_the_inventory() {
        let f = fixture();
        let org = Id::new_v7();

        f.service.transfer(f.cluster, org).await.unwrap();

        assert_eq!(f.memory.calls_at_write(), vec![0, 0]);
        assert_eq!(
            f.targets.calls(),
            vec![TargetCall::Transferred(cluster_target(f.cluster), org)]
        );
        assert_eq!(
            *f.memory.transfers.lock().unwrap(),
            vec![(f.trees.to_vec(), org)]
        );
    }

    #[tokio::test]
    async fn delete_leaves_the_members_to_the_store_and_reports_each_of_them() {
        let bus = Arc::new(Published::default());
        let f = fixture_with(bus.clone());

        f.service.delete(f.cluster).await.unwrap();

        assert_eq!(
            f.memory.calls_at_write(),
            vec![0],
            "the cluster's delete is the only write"
        );
        let left: Vec<Id<Tree>> = bus
            .0
            .lock()
            .unwrap()
            .iter()
            .filter_map(|e| match IrrigationEvent::from_domain(e) {
                Some(IrrigationEvent::TreeMovedBetweenClusters {
                    tree_id,
                    from,
                    to: None,
                }) if *from == Some(f.cluster) => Some(*tree_id),
                _ => None,
            })
            .collect();
        assert_eq!(left, f.trees);
    }

    #[tokio::test]
    async fn a_refused_tree_transfer_leaves_the_cluster_where_it_is() {
        let f = fixture();
        let owner = f.memory.clusters.lock().unwrap()[0].organization_id();
        *f.memory.refuse_transfers.lock().unwrap() = true;

        let err = f
            .service
            .transfer(f.cluster, Id::new_v7())
            .await
            .unwrap_err();

        assert_eq!(ServiceError::from(err).code(), "chore.tree.busy");
        assert_eq!(
            f.memory.clusters.lock().unwrap()[0].organization_id(),
            owner
        );
        assert!(f.memory.calls_at_write().is_empty());
        assert!(f.targets.calls().is_empty());
    }

    #[test]
    fn a_refusal_of_the_inventory_keeps_its_kind_and_code() {
        let err = ServiceError::from(command_error(TreeCommandError::Refused {
            kind: RefusalKind::Unprocessable,
            code: "trees.tree.not_yet_planted",
            message: "nope".into(),
        }));
        assert_eq!(err.code(), "trees.tree.not_yet_planted");
        assert!(matches!(
            err,
            ServiceError::Module {
                kind: ModuleErrorKind::Unprocessable,
                ..
            }
        ));
    }
}
