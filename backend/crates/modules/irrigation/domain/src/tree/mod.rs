//! What irrigation knows about soil and age when it rates a tree of the
//! `trees` inventory: the calibration tables and the errors of that rating.
//! The rating itself lives on [`crate::tree_state::TreeState`].

pub mod error;
pub(crate) mod volumetric_calibration;
pub(crate) mod watermark_calibration;

pub use error::TreeError;
pub use volumetric_calibration::{
    REW_CRIT, REW_MIN, VolumetricThresholds, rew_fraction, volumetric_thresholds,
};
