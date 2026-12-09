use domain::{
    authorization::{Action, Permission, ResourceKey},
    role::{CoreTemplate, RoleTemplateDeclaration, all_actions},
};
use trees_domain::TREE;

use crate::resources::{TREE_CLUSTER, WATERING_PLAN};

fn read(resources: impl IntoIterator<Item = ResourceKey>) -> Vec<Permission> {
    resources
        .into_iter()
        .map(|resource| Permission::new(resource, Action::Read))
        .collect()
}

/// `tree_care` and `route_planning` keep the tree rights they had before trees
/// became their own module.
pub fn declaration() -> RoleTemplateDeclaration {
    RoleTemplateDeclaration::new()
        .extend(
            CoreTemplate::ADMINISTRATOR,
            [TREE_CLUSTER, WATERING_PLAN]
                .into_iter()
                .flat_map(all_actions),
        )
        .extend(CoreTemplate::OBSERVER, read([TREE_CLUSTER, WATERING_PLAN]))
        .extend(CoreTemplate::SENSORS, read([TREE_CLUSTER]))
        .template(
            "tree_care",
            "Baumpflege",
            "Pflege von Bäumen und Baumgruppen",
            [TREE, TREE_CLUSTER]
                .into_iter()
                .flat_map(all_actions)
                .chain(read([ResourceKey::SENSOR, ResourceKey::REGION])),
        )
        .template(
            "route_planning",
            "Routenplanung",
            "Planung von Bewässerungsrouten",
            [
                WATERING_PLAN,
                ResourceKey::VEHICLE,
                ResourceKey::START_POINT,
            ]
            .into_iter()
            .flat_map(all_actions)
            .chain(read([
                TREE,
                TREE_CLUSTER,
                ResourceKey::SENSOR,
                ResourceKey::REGION,
            ])),
        )
}

#[cfg(test)]
mod tests {
    use domain::role::{RoleTemplateCatalog, RoleTemplateDeclaration};

    use super::*;
    use crate::resources;

    #[test]
    fn declaration_fits_the_catalog_with_the_inventorys_resources() {
        let core = CoreTemplate::ALL
            .into_iter()
            .zip(["Eins", "Zwei", "Drei"])
            .fold(RoleTemplateDeclaration::new(), |d, (key, name)| {
                d.template(key, name, "Stub", [])
            });
        let catalog = RoleTemplateCatalog::new(
            core,
            [(
                crate::key(),
                resources::ALL.into_iter().chain([TREE]).collect(),
                declaration(),
            )],
        )
        .unwrap();
        assert_eq!(catalog.templates().len(), 5);
    }
}
