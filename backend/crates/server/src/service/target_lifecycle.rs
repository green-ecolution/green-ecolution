use std::sync::Arc;

use domain::{Id, organization::Organization, target::TargetRef};

use super::{ServiceError, comment_service::CommentService, sensor_service::SensorService};

/// The core's part of a module object's lifecycle: what hangs on the object
/// in core tables without a cascading key.
pub struct TargetLifecycleService {
    sensors: Arc<SensorService>,
    comments: Arc<CommentService>,
}

impl TargetLifecycleService {
    pub fn new(sensors: Arc<SensorService>, comments: Arc<CommentService>) -> Self {
        Self { sensors, comments }
    }

    /// The sensor stays activated, only its target goes.
    #[tracing::instrument(level = "debug", skip_all, fields(target.module = %target.module, target.kind = %target.kind, target.id = %target.id))]
    pub async fn deleted(&self, target: &TargetRef) -> Result<(), ServiceError> {
        self.sensors.release_target(target).await?;
        let deleted_comments = self.comments.delete_for_target(target).await?;
        tracing::debug!(deleted_comments, "removed comments of a deleted target");
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all, fields(target.module = %target.module, target.kind = %target.kind, target.id = %target.id, organization.id = %org))]
    pub async fn transferred(
        &self,
        target: &TargetRef,
        org: Id<Organization>,
    ) -> Result<(), ServiceError> {
        self.sensors.transfer_by_target(target, org).await
    }
}
