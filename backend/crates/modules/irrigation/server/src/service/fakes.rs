//! In-memory repositories for the service tests. Every write notes how many
//! lifecycle calls had reached the core by then, so a test can pin the order.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use chrono::{DateTime, Utc};
use domain::{
    Id, RepositoryError,
    authorization::Visibility,
    organization::Organization,
    sensor::{
        SensorId,
        data::{DepthSeries, SeriesBucket},
    },
    shared::{
        coordinates::Coordinate,
        pagination::{Pagination, SearchPage},
    },
};
use irrigation_domain::{
    cluster::{
        ClusterBoundaryView, ClusterMarker, ClusterStatistics, ClusterWateringEvent, TreeCluster,
        TreeClusterDraft, TreeClusterReader, TreeClusterSearchQuery, TreeClusterView,
        TreeClusterWriter, snapshot::TreeClusterSnapshot,
    },
    tree_state::{TreeState, TreeStateReader, TreeStateWriter},
    watering_status::WateringStatus,
};
use module_kit::fakes::FakeTargets;
use trees_domain::{
    port::{RefusalKind, TreeCommandError, TreeCommands, TreeDirectory},
    tree::Tree,
};

use crate::{infra::pg_tree_state::TreeSensors, service::cluster_service::TreeAccess};

type Transfer = (Vec<Id<Tree>>, Id<Organization>);

pub struct Memory {
    pub states: Mutex<Vec<TreeState>>,
    pub clusters: Mutex<Vec<TreeCluster>>,
    pub transfers: Mutex<Vec<Transfer>>,
    pub refuse_transfers: Mutex<bool>,
    targets: Arc<FakeTargets>,
    calls_at_write: Mutex<Vec<usize>>,
}

impl Memory {
    pub fn new(targets: Arc<FakeTargets>) -> Self {
        Self {
            states: Mutex::new(Vec::new()),
            clusters: Mutex::new(Vec::new()),
            transfers: Mutex::new(Vec::new()),
            refuse_transfers: Mutex::new(false),
            targets,
            calls_at_write: Mutex::new(Vec::new()),
        }
    }

    /// One entry per write: the number of lifecycle calls made before it.
    pub fn calls_at_write(&self) -> Vec<usize> {
        self.calls_at_write.lock().unwrap().clone()
    }

    fn record_write(&self) {
        self.calls_at_write
            .lock()
            .unwrap()
            .push(self.targets.calls().len());
    }

    pub fn tree_access(self: &Arc<Self>) -> TreeAccess {
        TreeAccess {
            directory: self.clone(),
            commands: self.clone(),
            states: self.clone(),
            state_writer: self.clone(),
            sensors: self.clone(),
        }
    }
}

/// A member of `cluster`, as irrigation stores it.
pub fn member(cluster: Id<TreeCluster>) -> TreeState {
    let mut state = TreeState::empty(Id::new_v7());
    state.move_to_cluster(Some(cluster));
    state
}

pub fn cluster(org: Id<Organization>, id: Id<TreeCluster>, trees: &[Id<Tree>]) -> TreeCluster {
    TreeCluster::reconstitute(TreeClusterSnapshot {
        id: id.value(),
        name: "Cluster".into(),
        address: "Stadtpark 1".into(),
        description: String::new(),
        watering_status: WateringStatus::Unknown,
        last_watered: None,
        moisture_level: 0.0,
        region_id: None,
        archived: false,
        latitude: None,
        longitude: None,
        soil_condition: None,
        tree_ids: trees.iter().map(|t| t.value()).collect(),
        provider: None,
        additional_info: None,
        organization_id: org.value(),
    })
}

#[async_trait::async_trait]
impl TreeDirectory for Memory {
    async fn by_ids(&self, _ids: &[Id<Tree>]) -> Result<Vec<Tree>, RepositoryError> {
        Ok(Vec::new())
    }
}

#[async_trait::async_trait]
impl TreeCommands for Memory {
    async fn transfer(
        &self,
        ids: &[Id<Tree>],
        to: Id<Organization>,
    ) -> Result<(), TreeCommandError> {
        if *self.refuse_transfers.lock().unwrap() {
            return Err(TreeCommandError::Refused {
                kind: RefusalKind::Conflict,
                code: "chore.tree.busy",
                message: "busy".into(),
            });
        }
        self.record_write();
        self.transfers.lock().unwrap().push((ids.to_vec(), to));
        Ok(())
    }
}

#[async_trait::async_trait]
impl TreeSensors for Memory {
    async fn sensor_ids(
        &self,
        _ids: &[Id<Tree>],
    ) -> Result<HashMap<Id<Tree>, SensorId>, RepositoryError> {
        Ok(HashMap::new())
    }
    async fn cluster_of_sensor(
        &self,
        _sensor: &SensorId,
    ) -> Result<Option<Id<TreeCluster>>, RepositoryError> {
        Ok(None)
    }
}

#[async_trait::async_trait]
impl TreeStateReader for Memory {
    async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<TreeState>, RepositoryError> {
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
        cluster: Id<TreeCluster>,
    ) -> Result<Vec<TreeState>, RepositoryError> {
        Ok(self
            .states
            .lock()
            .unwrap()
            .iter()
            .filter(|s| s.cluster_id() == Some(cluster))
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl TreeStateWriter for Memory {
    async fn save_status(&self, state: &TreeState) -> Result<(), RepositoryError> {
        self.record_write();
        let mut states = self.states.lock().unwrap();
        if let Some(slot) = states.iter_mut().find(|s| s.tree_id == state.tree_id) {
            *slot = state.clone();
        }
        Ok(())
    }
    async fn leave_cluster(
        &self,
        _tree: Id<Tree>,
        _cluster: Id<TreeCluster>,
    ) -> Result<bool, RepositoryError> {
        unimplemented!()
    }
}

#[async_trait::async_trait]
impl TreeClusterReader for Memory {
    async fn by_id(&self, id: Id<TreeCluster>) -> Result<TreeCluster, RepositoryError> {
        self.clusters
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .ok_or(RepositoryError::NotFound)
    }
    async fn by_ids(&self, _ids: &[Id<TreeCluster>]) -> Result<Vec<TreeCluster>, RepositoryError> {
        unimplemented!()
    }
    async fn view_by_id(&self, _id: Id<TreeCluster>) -> Result<TreeClusterView, RepositoryError> {
        unimplemented!()
    }
    async fn view_by_ids(
        &self,
        _ids: &[Id<TreeCluster>],
    ) -> Result<Vec<TreeClusterView>, RepositoryError> {
        unimplemented!()
    }
    async fn view_search(
        &self,
        _query: TreeClusterSearchQuery,
        _pagination: Pagination,
    ) -> Result<SearchPage<TreeClusterView>, RepositoryError> {
        unimplemented!()
    }
    async fn view_markers(
        &self,
        _visible: Visibility,
    ) -> Result<Vec<ClusterMarker>, RepositoryError> {
        unimplemented!()
    }
    async fn boundaries(
        &self,
        _visible: Visibility,
    ) -> Result<Vec<ClusterBoundaryView>, RepositoryError> {
        unimplemented!()
    }
    async fn center_point(
        &self,
        _id: Id<TreeCluster>,
    ) -> Result<Option<Coordinate>, RepositoryError> {
        unimplemented!()
    }
    async fn statistics(&self, _visible: Visibility) -> Result<ClusterStatistics, RepositoryError> {
        unimplemented!()
    }
    async fn soil_moisture_series(
        &self,
        _id: Id<TreeCluster>,
        _from: DateTime<Utc>,
        _to: DateTime<Utc>,
        _bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, RepositoryError> {
        unimplemented!()
    }
    async fn just_watered_before(
        &self,
        _org: Id<Organization>,
        _cutoff: DateTime<Utc>,
    ) -> Result<Vec<TreeCluster>, RepositoryError> {
        unimplemented!()
    }
    async fn watering_events(
        &self,
        _id: Id<TreeCluster>,
    ) -> Result<Vec<ClusterWateringEvent>, RepositoryError> {
        unimplemented!()
    }
}

#[async_trait::async_trait]
impl TreeClusterWriter for Memory {
    async fn save_new(&self, _draft: TreeClusterDraft) -> Result<TreeCluster, RepositoryError> {
        unimplemented!()
    }
    async fn save(&self, _cluster: &TreeCluster) -> Result<(), RepositoryError> {
        unimplemented!()
    }
    async fn save_without_members(&self, cluster: &TreeCluster) -> Result<(), RepositoryError> {
        self.record_write();
        let mut clusters = self.clusters.lock().unwrap();
        if let Some(slot) = clusters.iter_mut().find(|c| c.id == cluster.id) {
            *slot = cluster.clone();
        }
        Ok(())
    }
    async fn delete(&self, id: Id<TreeCluster>) -> Result<(), RepositoryError> {
        self.record_write();
        self.clusters.lock().unwrap().retain(|c| c.id != id);
        // As the foreign key does.
        for state in self.states.lock().unwrap().iter_mut() {
            if state.cluster_id() == Some(id) {
                state.move_to_cluster(None);
            }
        }
        Ok(())
    }
    async fn archive(&self, _id: Id<TreeCluster>) -> Result<(), RepositoryError> {
        unimplemented!()
    }
    async fn refresh_boundary(&self, _id: Id<TreeCluster>) -> Result<(), RepositoryError> {
        unimplemented!()
    }
    async fn mark_last_watered(
        &self,
        _ids: &[Id<TreeCluster>],
        _at: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        unimplemented!()
    }
}
