//! The core services a module may call, as traits the server implements.
//!
//! A module holds these instead of the concrete services, so it compiles
//! without the server and its unit tests run against the fakes.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::{
    Id,
    authorization::{AccessContext, Caller, OrgHierarchy, Permission, Visibility},
    module::ModuleKey,
    operation_plan::{OperationPlanSearchQuery, OperationPlanView},
    organization::{Organization, root_organization_id},
    planning::StopRef,
    plugin::Plugin,
    sensor::{
        SensorId, SensorSearchQuery, SensorView,
        data::{DepthSeries, SeriesBucket},
    },
    sensor_model::AbilityKey,
    shared::pagination::{Page, Pagination, SearchPage},
    target::TargetRef,
};
use uuid::Uuid;

use crate::error::ServiceError;

#[async_trait]
pub trait Authorizer: Send + Sync {
    async fn context_for(&self, caller: Caller) -> Result<AccessContext, ServiceError>;
    async fn require(
        &self,
        caller: Caller,
        permission: Permission,
        org: Id<Organization>,
    ) -> Result<(), ServiceError>;
    async fn visible_orgs_for(
        &self,
        caller: Caller,
        permission: Permission,
    ) -> Result<Visibility, ServiceError>;
    async fn hierarchy(&self) -> Result<OrgHierarchy, ServiceError>;
    /// `false` under the demo bypass (`auth.enabled = false`).
    fn enforced(&self) -> bool;
}

#[async_trait]
pub trait UserDirectory: Send + Sync {
    async fn organization_of(
        &self,
        user_id: Uuid,
    ) -> Result<Option<Id<Organization>>, ServiceError>;
}

#[async_trait]
pub trait SensorPort: Send + Sync {
    async fn view_by_id(&self, id: &SensorId) -> Result<SensorView, ServiceError>;
    async fn view_by_ids(&self, ids: &[SensorId]) -> Result<Vec<SensorView>, ServiceError>;
    async fn search_view(
        &self,
        query: SensorSearchQuery,
        pagination: Pagination,
    ) -> Result<SearchPage<SensorView>, ServiceError>;
    async fn series(
        &self,
        id: &SensorId,
        ability: &AbilityKey,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, ServiceError>;
}

#[async_trait]
pub trait PlanPort: Send + Sync {
    async fn search_view(
        &self,
        query: OperationPlanSearchQuery,
        pagination: Pagination,
    ) -> Result<Page<OperationPlanView>, ServiceError>;
    /// Called in the same flow that deletes the object behind `stop`; finished
    /// plans lose the entry as well. Returns how many plans lost the stop.
    async fn remove_stop(&self, module: &ModuleKey, stop: StopRef) -> Result<u64, ServiceError>;
}

/// What the core keeps about a module's object besides the object itself.
/// The module calls it after its own write succeeded.
#[async_trait]
pub trait TargetLifecycle: Send + Sync {
    /// After the module deleted the object: frees its sensor, deletes its comments.
    async fn deleted(&self, target: &TargetRef) -> Result<(), ServiceError>;
    /// After the module moved the object: its sensor follows.
    async fn transferred(
        &self,
        target: &TargetRef,
        org: Id<Organization>,
    ) -> Result<(), ServiceError>;
}

#[async_trait]
pub trait PluginKeyVerifier: Send + Sync {
    /// `false` while `plugins.enabled` is off.
    fn enabled(&self) -> bool;
    /// Resolves the plain API key from the `Authorization` header to its plugin.
    async fn authenticate(&self, raw_key: &str) -> Result<Plugin, ServiceError>;
}

/// Target org for a create: explicit payload wins, then the scope the caller
/// picked, then the acting user's own organization; the demo bypass falls
/// back to the root org.
pub async fn resolve_target_org(
    users: &dyn UserDirectory,
    authorization: &dyn Authorizer,
    caller: Caller,
    payload_org: Option<Uuid>,
) -> Result<Id<Organization>, ServiceError> {
    if let Some(org) = payload_org {
        return Ok(Id::new(org));
    }
    if let Some(scope) = caller.scope {
        return Ok(scope);
    }
    if let Some(org) = users.organization_of(caller.user_id).await? {
        return Ok(org);
    }
    if !authorization.enforced() {
        return Ok(root_organization_id());
    }
    Err(ServiceError::MissingOrganization)
}
