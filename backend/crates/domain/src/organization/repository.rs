use std::collections::HashMap;

use async_trait::async_trait;

use crate::{
    Id, RepositoryError,
    authorization::OrgHierarchy,
    organization::{Organization, OrganizationDraft, OrganizationResourceCounts},
    role::Role,
};

#[async_trait]
pub trait OrganizationReader: Send + Sync {
    async fn all(&self) -> Result<Vec<Organization>, RepositoryError>;
    async fn by_id(&self, id: Id<Organization>) -> Result<Organization, RepositoryError>;
    /// Loads the full parent map in one query; the tree is small by design.
    async fn hierarchy(&self) -> Result<OrgHierarchy, RepositoryError>;
    /// Directly assigned user count per organization, in one query. Organizations
    /// without users are absent from the map.
    async fn member_counts(&self) -> Result<HashMap<Id<Organization>, i64>, RepositoryError>;
    /// Sensors, non-archived vehicles and plans per organization, each summed
    /// over the organization's subtree. Every organization has an entry.
    async fn resource_counts(
        &self,
    ) -> Result<HashMap<Id<Organization>, OrganizationResourceCounts>, RepositoryError>;
}

#[async_trait]
pub trait OrganizationWriter: Send + Sync {
    /// Persists the organization and org-owned copies of the stored template
    /// rows with the given ids in one transaction (permissions this build does
    /// not register are kept) — a new org must never be observable without its
    /// default roles.
    async fn save_new(
        &self,
        draft: OrganizationDraft,
        templates: Vec<Role>,
    ) -> Result<Organization, RepositoryError>;
    async fn save(&self, org: &Organization) -> Result<(), RepositoryError>;
    async fn delete(&self, id: Id<Organization>) -> Result<(), RepositoryError>;
}
