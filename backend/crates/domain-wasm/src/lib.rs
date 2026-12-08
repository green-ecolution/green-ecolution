//! WebAssembly bindings for the Green Ecolution domain layer.
//!
//! Thin `#[wasm_bindgen]` wrappers around value-object constructors and
//! per-aggregate draft validators. No business logic lives here.

mod bins;
mod coerce;
mod field_validators;
mod irrigation;
mod issue;
mod plan_draft;
mod trees;
mod vehicle_draft;
mod waste;

pub use issue::ValidationIssue;
