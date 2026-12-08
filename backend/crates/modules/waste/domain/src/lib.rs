//! Waste module domain: the fill level and emptying of bins and the collection
//! rules. Depends on the core `domain` and on `bins-domain`, the inventory it
//! builds on.

pub mod bin_state;
pub mod fill;
pub mod sensor;
pub mod settings;
// Backs the `waste*` bin validators in domain-wasm until the frontend uses `bins`.
pub mod values;

use domain::{
    capacity::{CapacityKind, CapacityKindSpec},
    module::ModuleKey,
};

pub const KEY: &str = "waste";

pub fn key() -> ModuleKey {
    ModuleKey::new(KEY).expect("static key is valid")
}

pub const CARGO_VOLUME: &str = "cargo_volume";

pub fn capacity_kind() -> CapacityKind {
    CapacityKind::new(CARGO_VOLUME).expect("static capacity kind is valid")
}

/// Collection tours fill their cargo space and must unload before they return.
pub fn capacity_kind_spec() -> CapacityKindSpec {
    CapacityKindSpec {
        kind: capacity_kind(),
        unit: "l",
        returns_replenished: true,
    }
}
