//! The migrations that grew until each owner got one base. They stay for the
//! databases that still carry them.

use sqlx::migrate::Migrator;

pub mod snapshot;
mod switch;

pub use switch::{HistoryError, LAST_BASE, Measurement, Report, State, migrate, state, switch};

pub static ARCHIVE: Migrator = sqlx::migrate!("./legacy_migrations");
