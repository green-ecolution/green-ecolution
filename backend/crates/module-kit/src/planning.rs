//! Shared plumbing for a module's `PlanningProvider::resolve_stops`.

use domain::{
    Id,
    authorization::OrgHierarchy,
    organization::Organization,
    planning::{PlanningError, ResolvedStop, StopRef},
};
use uuid::Uuid;

/// Resolves every stop against the loaded `items` in the order given. A stop
/// without an item is unknown; an item owned outside `org`'s subtree is a
/// mismatch.
pub fn resolve_in_order<T>(
    stops: &[StopRef],
    org: Id<Organization>,
    hierarchy: &OrgHierarchy,
    items: &[T],
    id_of: impl Fn(&T) -> Uuid,
    owner_of: impl Fn(&T) -> Id<Organization>,
    resolve: impl Fn(&StopRef, &T) -> ResolvedStop,
) -> Result<Vec<ResolvedStop>, PlanningError> {
    stops
        .iter()
        .map(|stop| {
            let item = items
                .iter()
                .find(|item| id_of(item) == stop.value())
                .ok_or(PlanningError::UnknownStop(*stop))?;
            if !hierarchy.is_descendant_or_self(owner_of(item), org) {
                return Err(PlanningError::OrganizationMismatch);
            }
            Ok(resolve(stop, item))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Thing {
        id: Uuid,
        owner: Id<Organization>,
    }

    fn resolved(stop: &StopRef, _: &Thing) -> ResolvedStop {
        ResolvedStop {
            stop: *stop,
            label: stop.to_string(),
            location: None,
            demand: 1.0,
        }
    }

    fn run(
        stops: &[StopRef],
        org: Id<Organization>,
        hierarchy: &OrgHierarchy,
        things: &[Thing],
    ) -> Result<Vec<ResolvedStop>, PlanningError> {
        resolve_in_order(
            stops,
            org,
            hierarchy,
            things,
            |t| t.id,
            |t| t.owner,
            resolved,
        )
    }

    fn setup() -> (Id<Organization>, Id<Organization>, OrgHierarchy) {
        let root = Id::new_v7();
        let child = Id::new_v7();
        let hierarchy = OrgHierarchy::from_pairs([(root, None), (child, Some(root))]);
        (root, child, hierarchy)
    }

    #[test]
    fn keeps_the_given_order() {
        let (root, child, hierarchy) = setup();
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        let things = [
            Thing { id: a, owner: root },
            Thing {
                id: b,
                owner: child,
            },
        ];
        let stops = [StopRef::new(b), StopRef::new(a)];

        let out = run(&stops, root, &hierarchy, &things).unwrap();

        let order: Vec<_> = out.iter().map(|s| s.stop).collect();
        assert_eq!(order, stops);
    }

    #[test]
    fn an_unknown_stop_is_named() {
        let (root, _, hierarchy) = setup();
        let missing = StopRef::new(Uuid::now_v7());

        let err = run(&[missing], root, &hierarchy, &[]).unwrap_err();

        assert!(matches!(err, PlanningError::UnknownStop(s) if s == missing));
    }

    #[test]
    fn a_stop_outside_the_subtree_is_a_mismatch() {
        let (root, child, hierarchy) = setup();
        let id = Uuid::now_v7();
        let things = [Thing { id, owner: root }];

        let err = run(&[StopRef::new(id)], child, &hierarchy, &things).unwrap_err();

        assert!(matches!(err, PlanningError::OrganizationMismatch));
    }
}
