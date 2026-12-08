//! The only surface a feature module may use from the core.
//!
//! Restructuring the core server therefore cannot break a module, as long as this crate keeps its promises.

pub mod access;
pub mod config;
pub mod error;
pub mod events;
#[cfg(any(test, feature = "fakes"))]
pub mod fakes;
pub mod http;
pub mod lifecycle;
pub mod list;
pub mod module;
pub mod planning;
pub mod ports;
pub mod provided;
pub mod published;
pub mod seeds;
pub mod sensor_parsers;
pub mod settings;
