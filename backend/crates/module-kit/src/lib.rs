//! The only surface a feature module may use from the core.
//!
//! Restructuring the core server therefore cannot break a module, as long as this crate keeps its promises.

pub mod error;
pub mod http;
pub mod list;
