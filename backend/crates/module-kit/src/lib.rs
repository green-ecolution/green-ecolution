//! The only surface a feature module may use from the core.
//!
//! Restructuring the core server therefore cannot break a module, as long as this crate keeps its promises.

pub mod access;
pub mod error;
pub mod events;
#[cfg(any(test, feature = "fakes"))]
pub mod fakes;
pub mod http;
pub mod list;
pub mod ports;
pub mod seeds;
pub mod sensor_parsers;
