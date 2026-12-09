use async_trait::async_trait;
use chrono::{DateTime, Utc};

use domain::{
    Id, RepositoryError,
    authorization::Visibility,
    organization::Organization,
    sensor::data::{DepthSeries, SeriesBucket},
    shared::{
        coordinates::Coordinate,
        pagination::{Pagination, SearchPage},
    },
};

use crate::cluster::{
    ClusterBoundaryView, ClusterMarker, ClusterStatistics, ClusterWateringEvent, TreeCluster,
    TreeClusterDraft, TreeClusterSearchQuery, TreeClusterView,
};

/// Read-side access to tree clusters, including aggregate hydration and the
/// HTTP-friendly [`TreeClusterView`] read model.
#[async_trait]
pub trait TreeClusterReader: Send + Sync {
    async fn by_id(&self, id: Id<TreeCluster>) -> Result<TreeCluster, RepositoryError>;
    async fn by_ids(&self, ids: &[Id<TreeCluster>]) -> Result<Vec<TreeCluster>, RepositoryError>;

    async fn view_by_id(&self, id: Id<TreeCluster>) -> Result<TreeClusterView, RepositoryError>;
    async fn view_by_ids(
        &self,
        ids: &[Id<TreeCluster>],
    ) -> Result<Vec<TreeClusterView>, RepositoryError>;
    async fn view_search(
        &self,
        query: TreeClusterSearchQuery,
        pagination: Pagination,
    ) -> Result<SearchPage<TreeClusterView>, RepositoryError>;

    /// Returns marker-projected clusters that have a centroid.
    /// Archived clusters and clusters without trees are excluded.
    async fn view_markers(
        &self,
        visible: Visibility,
    ) -> Result<Vec<ClusterMarker>, RepositoryError>;

    /// Returns one convex-hull boundary polygon (GeoJSON, buffered in meters)
    /// per non-archived cluster that has at least one geo-located tree.
    /// Clusters without trees are omitted.
    async fn boundaries(
        &self,
        visible: Visibility,
    ) -> Result<Vec<ClusterBoundaryView>, RepositoryError>;

    /// Returns the DB-persisted centroid for a cluster, or `None` if the
    /// cluster currently has no trees.
    async fn center_point(
        &self,
        id: Id<TreeCluster>,
    ) -> Result<Option<Coordinate>, RepositoryError>;

    async fn statistics(&self, visible: Visibility) -> Result<ClusterStatistics, RepositoryError>;

    /// Bucketed volumetric soil-moisture readings (mean/min/max per depth)
    /// from all sensors currently linked to the cluster's trees. Readings
    /// outside 0–100 % are sensor sentinels and are excluded.
    async fn soil_moisture_series(
        &self,
        id: Id<TreeCluster>,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, RepositoryError>;

    /// Clusters of this organization still flagged
    /// [`crate::watering_status::WateringStatus::JustWatered`] whose
    /// `last_watered` is older than `cutoff` (or missing entirely).
    async fn just_watered_before(
        &self,
        org: Id<Organization>,
        cutoff: DateTime<Utc>,
    ) -> Result<Vec<TreeCluster>, RepositoryError>;

    /// Finished watering-plan runs that included this cluster, newest first.
    async fn watering_events(
        &self,
        id: Id<TreeCluster>,
    ) -> Result<Vec<ClusterWateringEvent>, RepositoryError>;
}

/// Write-side access to tree clusters.
#[async_trait]
pub trait TreeClusterWriter: Send + Sync {
    /// Writes the cluster and makes `tree_ids` its members in one transaction.
    async fn save_new(&self, draft: TreeClusterDraft) -> Result<TreeCluster, RepositoryError>;
    /// Writes the cluster and makes `tree_ids` its members in one transaction.
    async fn save(&self, cluster: &TreeCluster) -> Result<(), RepositoryError>;
    /// Writes the cluster and leaves its members as stored, so a caller that
    /// did not change them cannot undo a membership change made meanwhile.
    async fn save_without_members(&self, cluster: &TreeCluster) -> Result<(), RepositoryError>;
    async fn delete(&self, id: Id<TreeCluster>) -> Result<(), RepositoryError>;
    async fn archive(&self, id: Id<TreeCluster>) -> Result<(), RepositoryError>;
    /// Re-derives the outline from the trees' current positions. The outline
    /// is not tracked by the aggregate, so whoever changes a cluster's trees
    /// or moves one of them has to call this afterwards.
    async fn refresh_boundary(&self, id: Id<TreeCluster>) -> Result<(), RepositoryError>;
    /// Sets `last_watered` on the given clusters and all their member trees.
    async fn mark_last_watered(
        &self,
        ids: &[Id<TreeCluster>],
        at: DateTime<Utc>,
    ) -> Result<(), RepositoryError>;
}
