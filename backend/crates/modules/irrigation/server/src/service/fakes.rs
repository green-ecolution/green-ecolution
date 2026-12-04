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
        distance::Distance,
        pagination::{Pagination, SearchPage},
    },
};
use irrigation_domain::{
    cluster::{
        ClusterBoundaryView, ClusterMarker, ClusterStatistics, ClusterWateringEvent, TreeCluster,
        TreeClusterDraft, TreeClusterReader, TreeClusterSearchQuery, TreeClusterView,
        TreeClusterWriter, snapshot::TreeClusterSnapshot,
    },
    tree::{
        PlantingYear, Tree, TreeDraft, TreeMarker, TreeReader, TreeSearchPage, TreeSearchQuery,
        TreeSnapshot, TreeView, TreeViewWithDistance, TreeWriter,
    },
    watering_status::WateringStatus,
};
use module_kit::fakes::FakeTargets;
use uuid::Uuid;

pub struct Memory {
    pub trees: Mutex<Vec<Tree>>,
    pub clusters: Mutex<Vec<TreeCluster>>,
    targets: Arc<FakeTargets>,
    calls_at_write: Mutex<Vec<usize>>,
}

impl Memory {
    pub fn new(targets: Arc<FakeTargets>) -> Self {
        Self {
            trees: Mutex::new(Vec::new()),
            clusters: Mutex::new(Vec::new()),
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
}

pub fn tree(org: Id<Organization>, cluster: Option<Id<TreeCluster>>) -> Tree {
    Tree::reconstitute(TreeSnapshot {
        id: Uuid::now_v7(),
        planting_year: 2020,
        species: "Tilia".into(),
        tree_number: "T-1".into(),
        latitude: 54.78,
        longitude: 9.43,
        description: None,
        last_watered: None,
        cluster_id: cluster.map(|c| c.value()),
        watering_status: WateringStatus::Unknown,
        provider: None,
        additional_info: None,
        organization_id: org.value(),
    })
}

pub fn cluster(org: Id<Organization>, id: Id<TreeCluster>, trees: &[&Tree]) -> TreeCluster {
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
        tree_ids: trees.iter().map(|t| t.id.value()).collect(),
        provider: None,
        additional_info: None,
        organization_id: org.value(),
    })
}

#[async_trait::async_trait]
impl TreeReader for Memory {
    async fn by_id(&self, id: Id<Tree>) -> Result<Tree, RepositoryError> {
        self.trees
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.id == id)
            .cloned()
            .ok_or(RepositoryError::NotFound)
    }
    async fn by_ids(&self, _ids: &[Id<Tree>]) -> Result<Vec<Tree>, RepositoryError> {
        unimplemented!()
    }
    async fn by_sensor_id(&self, _sensor_id: &SensorId) -> Result<Option<Tree>, RepositoryError> {
        unimplemented!()
    }
    async fn by_cluster_id(
        &self,
        cluster_id: Id<TreeCluster>,
    ) -> Result<Vec<Tree>, RepositoryError> {
        Ok(self
            .trees
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.cluster_id() == Some(cluster_id))
            .cloned()
            .collect())
    }
    async fn view_by_id(&self, _id: Id<Tree>) -> Result<TreeView, RepositoryError> {
        unimplemented!()
    }
    async fn view_by_ids(&self, _ids: &[Id<Tree>]) -> Result<Vec<TreeView>, RepositoryError> {
        unimplemented!()
    }
    async fn view_by_sensor_id(
        &self,
        _sensor_id: &SensorId,
    ) -> Result<Option<TreeView>, RepositoryError> {
        unimplemented!()
    }
    async fn sensor_ids(
        &self,
        _trees: &[Id<Tree>],
    ) -> Result<HashMap<Id<Tree>, SensorId>, RepositoryError> {
        unimplemented!()
    }
    async fn view_search(
        &self,
        _query: TreeSearchQuery,
        _pagination: Pagination,
    ) -> Result<TreeSearchPage, RepositoryError> {
        unimplemented!()
    }
    async fn view_nearest(
        &self,
        _coord: Coordinate,
        _radius: Distance,
        _limit: u32,
        _visible: Visibility,
    ) -> Result<Vec<TreeViewWithDistance>, RepositoryError> {
        unimplemented!()
    }
    async fn find_nearest(
        &self,
        _coord: Coordinate,
        _radius: Distance,
    ) -> Result<Option<Tree>, RepositoryError> {
        unimplemented!()
    }
    async fn view_markers(
        &self,
        _query: TreeSearchQuery,
    ) -> Result<Vec<TreeMarker>, RepositoryError> {
        unimplemented!()
    }
    async fn distinct_planting_years(
        &self,
        _visible: Visibility,
    ) -> Result<Vec<PlantingYear>, RepositoryError> {
        unimplemented!()
    }
}

#[async_trait::async_trait]
impl TreeWriter for Memory {
    async fn save_new(&self, _draft: TreeDraft) -> Result<Tree, RepositoryError> {
        unimplemented!()
    }
    async fn save(&self, tree: &Tree) -> Result<(), RepositoryError> {
        self.record_write();
        let mut trees = self.trees.lock().unwrap();
        if let Some(slot) = trees.iter_mut().find(|t| t.id == tree.id) {
            *slot = tree.clone();
        }
        Ok(())
    }
    async fn delete(&self, id: Id<Tree>) -> Result<(), RepositoryError> {
        self.record_write();
        self.trees.lock().unwrap().retain(|t| t.id != id);
        Ok(())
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
    async fn save(&self, cluster: &TreeCluster) -> Result<(), RepositoryError> {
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
