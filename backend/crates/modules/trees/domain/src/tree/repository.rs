use async_trait::async_trait;

use domain::{
    Id, RepositoryError,
    authorization::Visibility,
    shared::{
        coordinates::Coordinate,
        distance::Distance,
        pagination::{Pagination, SearchPage},
    },
};

use crate::{
    planting_year::PlantingYear,
    tree::{Tree, TreeDraft, TreeMarker, TreeSearchQuery, TreeView, TreeViewWithDistance},
};

pub type TreeSearchPage = SearchPage<TreeView>;

/// Read-side access to trees, including aggregate hydration and the
/// HTTP-friendly [`TreeView`] read model.
#[async_trait]
pub trait TreeReader: Send + Sync {
    async fn by_id(&self, id: Id<Tree>) -> Result<Tree, RepositoryError>;
    async fn by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<Tree>, RepositoryError>;

    async fn view_by_id(&self, id: Id<Tree>) -> Result<TreeView, RepositoryError>;
    async fn view_by_ids(&self, ids: &[Id<Tree>]) -> Result<Vec<TreeView>, RepositoryError>;
    async fn view_search(
        &self,
        query: TreeSearchQuery,
        pagination: Pagination,
    ) -> Result<TreeSearchPage, RepositoryError>;
    /// Returns trees within `radius` of `coord`, ordered by distance ascending,
    /// up to `limit` results.
    async fn view_nearest(
        &self,
        coord: Coordinate,
        radius: Distance,
        limit: u32,
        visible: Visibility,
    ) -> Result<Vec<TreeViewWithDistance>, RepositoryError>;

    /// Returns the [`Tree`] closest to `coord` within `radius`, or `Ok(None)`
    /// if no tree is within range.
    async fn find_nearest(
        &self,
        coord: Coordinate,
        radius: Distance,
    ) -> Result<Option<Tree>, RepositoryError>;

    /// Returns marker-projected trees matching `query`.
    ///
    /// Caller responsibility: pass `query.bbox` or filters that bound the
    /// result. Without a bbox, every tree is returned; the HTTP layer enforces
    /// the contract.
    async fn view_markers(
        &self,
        query: TreeSearchQuery,
    ) -> Result<Vec<TreeMarker>, RepositoryError>;

    async fn distinct_planting_years(
        &self,
        visible: Visibility,
    ) -> Result<Vec<PlantingYear>, RepositoryError>;
}

/// Write-side access to trees.
#[async_trait]
pub trait TreeWriter: Send + Sync {
    async fn save_new(&self, draft: TreeDraft) -> Result<Tree, RepositoryError>;
    async fn save(&self, tree: &Tree) -> Result<(), RepositoryError>;
    async fn delete(&self, id: Id<Tree>) -> Result<(), RepositoryError>;
}
