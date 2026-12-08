use thiserror::Error;

use domain::shared::error::ValidationError;

#[derive(Debug, Error, PartialEq)]
pub enum TreeError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    /// The planting year has not arrived yet, so the tree is not in the ground:
    /// no reading can describe it and no sensor can be attached to it.
    #[error("tree is not planted yet")]
    NotYetPlanted,
}
