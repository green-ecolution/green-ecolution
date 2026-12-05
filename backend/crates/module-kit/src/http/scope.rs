use uuid::Uuid;

use domain::{
    Id, RepositoryError,
    authorization::{AccessContext, Permission},
};

use crate::error::ServiceError;

pub use crate::ports::resolve_target_org;

/// Detail-endpoint gate: an invisible resource reads as 404, never 403,
/// so callers cannot probe for existence.
pub fn ensure_visible(
    ctx: &AccessContext,
    read: Permission,
    owner: Uuid,
) -> Result<(), ServiceError> {
    if ctx.allows_in(read, Id::new(owner)) {
        Ok(())
    } else {
        Err(RepositoryError::NotFound.into())
    }
}
