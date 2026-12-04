use domain::{Id, authorization::OrgHierarchy, organization::Organization};

/// The organizations whose start points serve a plan of `org`: itself, then
/// its ancestors nearest first (a depot is configured once at the tenant and
/// inherited down), then its sub-units. Sibling tenants never appear, so a
/// plan can neither start from nor refill at another tenant's station.
pub(crate) fn related_orgs_nearest_first(
    hierarchy: &OrgHierarchy,
    org: Id<Organization>,
) -> Vec<Id<Organization>> {
    let mut ranked: Vec<Id<Organization>> = hierarchy.ancestors_from_root(org);
    ranked.reverse();
    if ranked.is_empty() {
        ranked.push(org);
    }
    ranked.extend(
        hierarchy
            .descendants_or_self(org)
            .into_iter()
            .filter(|id| *id != org),
    );
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn org(n: u128) -> Id<Organization> {
        Id::new(uuid::Uuid::from_u128(n))
    }

    /// root(1) → tenant(2) → unit(3); tenant(4) is a sibling tenant.
    fn hierarchy() -> OrgHierarchy {
        OrgHierarchy::from_pairs([
            (org(1), None),
            (org(2), Some(org(1))),
            (org(3), Some(org(2))),
            (org(4), Some(org(1))),
        ])
    }

    #[test]
    fn related_orgs_are_self_then_ancestors_then_sub_units_never_siblings() {
        let ranked = related_orgs_nearest_first(&hierarchy(), org(2));
        assert_eq!(ranked, vec![org(2), org(1), org(3)]);
    }

    #[test]
    fn unknown_org_still_ranks_itself() {
        assert_eq!(
            related_orgs_nearest_first(&hierarchy(), org(9)),
            vec![org(9)]
        );
    }
}
