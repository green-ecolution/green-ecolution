use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::{
    Id,
    authorization::{AccessContext, Caller, OrgHierarchy, Permission, Visibility},
    module::ModuleKey,
    operation_plan::{OperationPlanSearchQuery, OperationPlanView},
    organization::Organization,
    planning::StopRef,
    sensor::{
        SensorId, SensorSearchQuery, SensorView,
        data::{DepthSeries, SeriesBucket},
    },
    sensor_model::AbilityKey,
    shared::pagination::{Page, Pagination, SearchPage},
    target::TargetRef,
};
use module_kit::ports::{Authorizer, CommentPort, PlanPort, SensorPort, UserDirectory};
use uuid::Uuid;

use crate::service::{
    ServiceError, authorization::AuthorizationService, comment_service::CommentService,
    operation_plan_service::OperationPlanService, sensor_service::SensorService,
    user_service::UserService,
};

#[async_trait]
impl Authorizer for AuthorizationService {
    async fn context_for(&self, caller: Caller) -> Result<AccessContext, ServiceError> {
        AuthorizationService::context_for(self, caller).await
    }

    async fn require(
        &self,
        caller: Caller,
        permission: Permission,
        org: Id<Organization>,
    ) -> Result<(), ServiceError> {
        AuthorizationService::require(self, caller, permission, org).await
    }

    async fn visible_orgs_for(
        &self,
        caller: Caller,
        permission: Permission,
    ) -> Result<Visibility, ServiceError> {
        AuthorizationService::visible_orgs_for(self, caller, permission).await
    }

    async fn hierarchy(&self) -> Result<OrgHierarchy, ServiceError> {
        AuthorizationService::hierarchy(self).await
    }

    fn enforced(&self) -> bool {
        AuthorizationService::enforced(self)
    }
}

#[async_trait]
impl UserDirectory for UserService {
    async fn organization_of(
        &self,
        user_id: Uuid,
    ) -> Result<Option<Id<Organization>>, ServiceError> {
        UserService::organization_of(self, user_id).await
    }
}

#[async_trait]
impl SensorPort for SensorService {
    async fn view_by_id(&self, id: &SensorId) -> Result<SensorView, ServiceError> {
        SensorService::view_by_id(self, id).await
    }

    async fn view_by_ids(&self, ids: &[SensorId]) -> Result<Vec<SensorView>, ServiceError> {
        SensorService::view_by_ids(self, ids).await
    }

    async fn search_view(
        &self,
        query: SensorSearchQuery,
        pagination: Pagination,
    ) -> Result<SearchPage<SensorView>, ServiceError> {
        SensorService::search_view(self, query, pagination).await
    }

    async fn series(
        &self,
        id: &SensorId,
        ability: &AbilityKey,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        bucket: SeriesBucket,
    ) -> Result<Vec<DepthSeries>, ServiceError> {
        SensorService::series(self, id, ability, from, to, bucket).await
    }

    async fn release_target(&self, target: &TargetRef) -> Result<(), ServiceError> {
        SensorService::release_target(self, target).await
    }

    async fn transfer_with_target(
        &self,
        id: &SensorId,
        target: Id<Organization>,
    ) -> Result<(), ServiceError> {
        SensorService::transfer_with_target(self, id, target).await
    }
}

#[async_trait]
impl PlanPort for OperationPlanService {
    async fn search_view(
        &self,
        query: OperationPlanSearchQuery,
        pagination: Pagination,
    ) -> Result<Page<OperationPlanView>, ServiceError> {
        OperationPlanService::search_view(self, query, pagination).await
    }

    async fn remove_stop(&self, module: &ModuleKey, stop: StopRef) -> Result<u64, ServiceError> {
        OperationPlanService::remove_stop(self, module, stop).await
    }
}

#[async_trait]
impl CommentPort for CommentService {
    async fn delete_for_target(&self, target: &TargetRef) -> Result<u64, ServiceError> {
        CommentService::delete_for_target(self, target).await
    }
}
