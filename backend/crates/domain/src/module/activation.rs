use std::collections::{BTreeMap, BTreeSet};

use super::ModuleKey;

/// A module's state in one organization: what the root allows and what the
/// tenant chose. Both live on the tenant's row; sub-organizations follow it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleState {
    pub released: bool,
    pub enabled: bool,
}

impl ModuleState {
    /// Usable in the organization: released by the root and switched on.
    pub fn active(self) -> bool {
        self.released && self.enabled
    }
}

/// Whose row decides for an organization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchHolder {
    /// The root is no tenant: always released, switched by `default_enabled`
    /// until it stores a switch of its own.
    Root,
    /// A tenant without a row has the module locked.
    Tenant,
}

pub fn module_state(
    holder: SwitchHolder,
    default_enabled: bool,
    row: Option<ModuleState>,
) -> ModuleState {
    match (holder, row) {
        (SwitchHolder::Root, row) => ModuleState {
            released: true,
            enabled: row.map_or(default_enabled, |r| r.enabled),
        },
        (SwitchHolder::Tenant, Some(row)) => row,
        (SwitchHolder::Tenant, None) => ModuleState {
            released: false,
            enabled: false,
        },
    }
}

/// What a module is for the activation derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleKind {
    Inventory,
    Task { builds_on: Option<ModuleKey> },
}

impl ModuleKind {
    pub fn builds_on(&self) -> Option<&ModuleKey> {
        match self {
            Self::Inventory => None,
            Self::Task { builds_on } => builds_on.as_ref(),
        }
    }
}

/// A module as a build registers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredModule {
    pub default_enabled: bool,
    pub kind: ModuleKind,
}

/// A module's own state next to the state it effectively has once the task
/// modules built on it are counted in. `own` is kept because writes compare
/// against what was set for the module itself, not against what is carried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedModule {
    pub own: ModuleState,
    pub effective: ModuleState,
    pub required_by_released: BTreeSet<ModuleKey>,
    pub required_by_active: BTreeSet<ModuleKey>,
}

/// A released task releases its inventory, an active task activates it. One
/// pass, no chains. A key missing in `kinds` counts as a task without
/// inventory.
pub fn resolve_requirements(
    own: &BTreeMap<ModuleKey, ModuleState>,
    kinds: &BTreeMap<ModuleKey, ModuleKind>,
) -> BTreeMap<ModuleKey, ResolvedModule> {
    own.iter()
        .map(|(key, &state)| {
            let requiring = |keep: fn(ModuleState) -> bool| -> BTreeSet<ModuleKey> {
                own.iter()
                    .filter(|(task, task_state)| {
                        keep(**task_state)
                            && kinds.get(*task).and_then(ModuleKind::builds_on) == Some(key)
                    })
                    .map(|(task, _)| task.clone())
                    .collect()
            };
            let required_by_released = requiring(|s| s.released);
            let required_by_active = requiring(ModuleState::active);
            let effective = ModuleState {
                released: state.released || !required_by_released.is_empty(),
                enabled: state.enabled || !required_by_active.is_empty(),
            };
            let resolved = ResolvedModule {
                own: state,
                effective,
                required_by_released,
                required_by_active,
            };
            (key.clone(), resolved)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: ModuleState = ModuleState {
        released: true,
        enabled: true,
    };
    const OFF: ModuleState = ModuleState {
        released: true,
        enabled: false,
    };

    #[test]
    fn the_root_is_always_released_and_follows_the_default_without_a_row() {
        assert_eq!(module_state(SwitchHolder::Root, true, None), ON);
        assert_eq!(module_state(SwitchHolder::Root, false, None), OFF);
    }

    #[test]
    fn the_roots_own_switch_beats_the_default() {
        assert_eq!(module_state(SwitchHolder::Root, true, Some(OFF)), OFF);
        let locked_row = ModuleState {
            released: false,
            enabled: true,
        };
        assert!(module_state(SwitchHolder::Root, false, Some(locked_row)).released);
    }

    #[test]
    fn a_tenant_without_a_row_is_locked_whatever_the_default() {
        let state = module_state(SwitchHolder::Tenant, true, None);
        assert!(!state.released);
        assert!(!state.active());
    }

    #[test]
    fn a_released_module_is_active_only_while_switched_on() {
        assert!(module_state(SwitchHolder::Tenant, false, Some(ON)).active());
        assert!(!module_state(SwitchHolder::Tenant, true, Some(OFF)).active());
    }

    #[test]
    fn a_locked_module_is_inactive_even_while_switched_on() {
        let locked = ModuleState {
            released: false,
            enabled: true,
        };
        assert!(!module_state(SwitchHolder::Tenant, true, Some(locked)).active());
    }

    fn key(value: &str) -> ModuleKey {
        ModuleKey::new(value).unwrap()
    }

    const LOCKED: ModuleState = ModuleState {
        released: false,
        enabled: false,
    };
    const RELEASED_OFF: ModuleState = ModuleState {
        released: true,
        enabled: false,
    };

    fn task_on(inventory: &str) -> ModuleKind {
        ModuleKind::Task {
            builds_on: Some(key(inventory)),
        }
    }

    fn kinds(entries: &[(&str, ModuleKind)]) -> BTreeMap<ModuleKey, ModuleKind> {
        entries
            .iter()
            .map(|(k, kind)| (key(k), kind.clone()))
            .collect()
    }

    fn own(entries: &[(&str, ModuleState)]) -> BTreeMap<ModuleKey, ModuleState> {
        entries.iter().map(|(k, s)| (key(k), *s)).collect()
    }

    fn keys(entries: &[&str]) -> BTreeSet<ModuleKey> {
        entries.iter().map(|k| key(k)).collect()
    }

    #[test]
    fn a_released_task_releases_its_inventory() {
        let resolved = resolve_requirements(
            &own(&[("b", LOCKED), ("t", RELEASED_OFF)]),
            &kinds(&[("b", ModuleKind::Inventory), ("t", task_on("b"))]),
        );
        let b = &resolved[&key("b")];
        assert!(b.effective.released);
        assert!(!b.effective.enabled);
        assert_eq!(b.required_by_released, keys(&["t"]));
        assert!(b.required_by_active.is_empty());
    }

    #[test]
    fn an_active_task_activates_its_inventory() {
        let resolved = resolve_requirements(
            &own(&[("b", LOCKED), ("t", ON)]),
            &kinds(&[("b", ModuleKind::Inventory), ("t", task_on("b"))]),
        );
        let b = &resolved[&key("b")];
        assert!(b.effective.active());
        assert_eq!(b.own, LOCKED);
        assert_eq!(b.required_by_released, keys(&["t"]));
        assert_eq!(b.required_by_active, keys(&["t"]));
    }

    #[test]
    fn the_own_value_survives_carrying() {
        let resolved = resolve_requirements(
            &own(&[("b", RELEASED_OFF), ("t", ON)]),
            &kinds(&[("b", ModuleKind::Inventory), ("t", task_on("b"))]),
        );
        let b = &resolved[&key("b")];
        assert_eq!(b.own, RELEASED_OFF);
        assert!(b.effective.active());
    }

    #[test]
    fn a_task_without_inventory_and_an_unrequired_inventory_stay_as_they_are() {
        let resolved = resolve_requirements(
            &own(&[("b", RELEASED_OFF), ("t", ON)]),
            &kinds(&[
                ("b", ModuleKind::Inventory),
                ("t", ModuleKind::Task { builds_on: None }),
            ]),
        );
        for k in ["b", "t"] {
            let r = &resolved[&key(k)];
            assert_eq!(r.effective, r.own);
            assert!(r.required_by_released.is_empty());
            assert!(r.required_by_active.is_empty());
        }
    }

    #[test]
    fn a_task_never_carries_another_module_than_its_inventory() {
        let resolved = resolve_requirements(
            &own(&[("b1", LOCKED), ("b2", LOCKED), ("t", ON)]),
            &kinds(&[
                ("b1", ModuleKind::Inventory),
                ("b2", ModuleKind::Inventory),
                ("t", task_on("b1")),
            ]),
        );
        let b2 = &resolved[&key("b2")];
        assert_eq!(b2.effective, b2.own);
        assert!(resolved[&key("b1")].effective.active());
    }

    #[test]
    fn only_the_matching_tasks_are_listed_as_requiring() {
        let resolved = resolve_requirements(
            &own(&[("b", LOCKED), ("t1", RELEASED_OFF), ("t2", ON)]),
            &kinds(&[
                ("b", ModuleKind::Inventory),
                ("t1", task_on("b")),
                ("t2", task_on("b")),
            ]),
        );
        let b = &resolved[&key("b")];
        assert_eq!(b.required_by_released, keys(&["t1", "t2"]));
        assert_eq!(b.required_by_active, keys(&["t2"]));

        let resolved = resolve_requirements(
            &own(&[("b", LOCKED), ("t1", RELEASED_OFF), ("t2", LOCKED)]),
            &kinds(&[
                ("b", ModuleKind::Inventory),
                ("t1", task_on("b")),
                ("t2", task_on("b")),
            ]),
        );
        let b = &resolved[&key("b")];
        assert_eq!(b.required_by_released, keys(&["t1"]));
        assert!(b.required_by_active.is_empty());
    }

    #[derive(Debug, Clone, Copy)]
    enum Target {
        Inventory,
        Task,
    }

    impl Target {
        fn key(self) -> ModuleKey {
            key(match self {
                Target::Inventory => "b",
                Target::Task => "t",
            })
        }
    }

    impl quickcheck::Arbitrary for Target {
        fn arbitrary(g: &mut quickcheck::Gen) -> Self {
            if bool::arbitrary(g) {
                Target::Inventory
            } else {
                Target::Task
            }
        }
    }

    #[derive(Debug, Clone)]
    enum Op {
        Release { target: Target, value: bool },
        Switch { target: Target, value: bool },
    }

    impl quickcheck::Arbitrary for Op {
        fn arbitrary(g: &mut quickcheck::Gen) -> Self {
            let (target, value) = (Target::arbitrary(g), bool::arbitrary(g));
            if bool::arbitrary(g) {
                Op::Release { target, value }
            } else {
                Op::Switch { target, value }
            }
        }
    }

    fn fold(ops: &[Op]) -> BTreeMap<ModuleKey, ModuleState> {
        let mut state: BTreeMap<ModuleKey, ModuleState> = BTreeMap::new();
        for op in ops {
            match *op {
                Op::Release { target, value } => {
                    let k = target.key();
                    match state.get_mut(&k) {
                        Some(row) => row.released = value,
                        None if value => {
                            state.insert(k, ON);
                        }
                        None => {}
                    }
                }
                Op::Switch { target, value } => {
                    state.entry(target.key()).or_insert(LOCKED).enabled = value;
                }
            }
        }
        state
    }

    #[quickcheck_macros::quickcheck]
    fn derivation_depends_only_on_the_final_own_values(ops: Vec<Op>) -> bool {
        let mut folded = fold(&ops);
        for k in ["b", "t"] {
            folded.entry(key(k)).or_insert(LOCKED);
        }
        let kinds = kinds(&[("b", ModuleKind::Inventory), ("t", task_on("b"))]);
        let resolved = resolve_requirements(&folded, &kinds);
        let (b, t) = (&resolved[&key("b")], &resolved[&key("t")]);

        let carried_up = !t.effective.active() || b.effective.active();
        let untouched = folded[&key("t")].released || b.effective == folded[&key("b")];
        carried_up && untouched
    }
}
