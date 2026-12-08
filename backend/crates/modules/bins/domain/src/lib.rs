//! Bins module domain: bins as inventory master data (number, place, size, owner).
//! Depends on the core `domain` only; fill level and collection belong to task modules.

pub mod bin;
pub mod port;
pub mod values;

use domain::{Id, authorization::ResourceKey, module::ModuleKey, target::TargetRef};

use crate::bin::Bin;

pub const KEY: &str = "bins";
pub const BIN_KIND: &str = "bin";
/// Keeps the key it had under waste: stored roles name it.
pub const WASTE_BIN: ResourceKey = ResourceKey::declare("waste_bin");

pub fn key() -> ModuleKey {
    ModuleKey::new(KEY).expect("static key is valid")
}

pub fn bin_target(id: Id<Bin>) -> TargetRef {
    TargetRef::new(KEY, BIN_KIND, id.value()).expect("static keys are valid")
}

pub fn is_bin(target: &TargetRef) -> bool {
    target.module.as_str() == KEY && target.kind.as_str() == BIN_KIND
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn bin_target_round_trips() {
        let id = Id::<Bin>::new(Uuid::now_v7());
        let target = bin_target(id);
        assert!(is_bin(&target));
        assert_eq!(target.id, id.value());
        let waste = TargetRef::new("waste", "bin", id.value()).unwrap();
        assert!(!is_bin(&waste));
    }
}
