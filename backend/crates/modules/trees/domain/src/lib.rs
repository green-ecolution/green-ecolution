//! Trees module domain: trees as inventory master data (number, species,
//! planting year, position, owner). Depends on the core `domain` only; watering
//! state belongs to task modules.

pub mod events;
pub mod planting_year;
pub mod port;
pub mod tree;
pub mod values;

use domain::{Id, authorization::ResourceKey, module::ModuleKey, target::TargetRef};

use crate::tree::Tree;

pub const KEY: &str = "trees";
pub const TREE_KIND: &str = "tree";
pub const TREE: ResourceKey = ResourceKey::declare("tree");

pub fn key() -> ModuleKey {
    ModuleKey::new(KEY).expect("static key is valid")
}

pub fn tree_target(id: Id<Tree>) -> TargetRef {
    TargetRef::new(KEY, TREE_KIND, id.value()).expect("static keys are valid")
}

pub fn is_tree(target: &TargetRef) -> bool {
    target.module.as_str() == KEY && target.kind.as_str() == TREE_KIND
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn tree_target_round_trips() {
        let id = Id::<Tree>::new(Uuid::now_v7());
        let target = tree_target(id);
        assert!(is_tree(&target));
        assert_eq!(target.id, id.value());
        let foreign = TargetRef::new("irrigation", "tree", id.value()).unwrap();
        assert!(!is_tree(&foreign));
    }
}
