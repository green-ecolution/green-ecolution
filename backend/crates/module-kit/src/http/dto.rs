use serde::{Deserialize, Serialize};

use crate::http::pagination::PaginationResponse;
use domain::shared::{
    pagination::{Page, Pagination},
    sort::SortDirection,
};

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ListResponse<T: Serialize + utoipa::ToSchema> {
    pub data: Vec<T>,
    pub pagination: PaginationResponse,
}

impl<T: Serialize + utoipa::ToSchema> ListResponse<T> {
    /// Build a `ListResponse` from a domain `Page` using the standard `T: From<&D>` conversion.
    pub fn from_page<D>(page: Page<D>, pagination: &Pagination) -> Self
    where
        T: for<'a> From<&'a D>,
    {
        Self {
            data: page.items.iter().map(T::from).collect(),
            pagination: PaginationResponse::new(page.total, pagination),
        }
    }

    /// Build a `ListResponse` from a domain `Page` with a custom mapping closure.
    /// Use this when the DTO needs additional context (e.g. a sensor map) beyond the domain item.
    pub fn from_page_with<D, F>(page: Page<D>, pagination: &Pagination, map_fn: F) -> Self
    where
        F: FnMut(&D) -> T,
    {
        Self {
            data: page.items.iter().map(map_fn).collect(),
            pagination: PaginationResponse::new(page.total, pagination),
        }
    }

    /// Adds the pre-filter total to the pagination block.
    pub fn with_total_unfiltered(mut self, total_unfiltered: u64) -> Self {
        self.pagination = self.pagination.with_total_unfiltered(total_unfiltered);
        self
    }

    /// Like [`Self::from_page_with`], but drops items the mapping declines.
    /// Use this when a data inconsistency in a single item (logged by the
    /// caller) must not take down the whole list response. `total` still
    /// reflects the unfiltered count.
    pub fn from_page_filter_map<D, F>(page: Page<D>, pagination: &Pagination, map_fn: F) -> Self
    where
        F: FnMut(&D) -> Option<T>,
    {
        Self {
            data: page.items.iter().filter_map(map_fn).collect(),
            pagination: PaginationResponse::new(page.total, pagination),
        }
    }
}

/// Request body for transferring a resource's ownership to another
/// organization.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct TransferRequest {
    #[schema(example = "0190a8e9-7c4f-7000-8000-000000000000")]
    pub organization_id: uuid::Uuid,
}

#[derive(Debug, Clone, Copy, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SortOrderParam {
    Asc,
    Desc,
}

impl From<SortOrderParam> for SortDirection {
    fn from(value: SortOrderParam) -> Self {
        match value {
            SortOrderParam::Asc => Self::Ascending,
            SortOrderParam::Desc => Self::Descending,
        }
    }
}
