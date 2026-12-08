use bins_domain::WASTE_BIN;
use domain::{
    authorization::{Action, Permission, ResourceKey},
    role::{CoreTemplate, RoleTemplateDeclaration, all_actions},
};

use crate::resources::COLLECTION_PLAN;

/// `waste_collection` keeps the bin rights it had before bins became their own module.
pub fn declaration() -> RoleTemplateDeclaration {
    let read = |resource| Permission::new(resource, Action::Read);
    RoleTemplateDeclaration::new()
        .extend(CoreTemplate::ADMINISTRATOR, all_actions(COLLECTION_PLAN))
        .extend(CoreTemplate::OBSERVER, [read(COLLECTION_PLAN)])
        .template(
            "waste_collection",
            "Abfallsammlung",
            "Behälter und Leerungstouren",
            [COLLECTION_PLAN, WASTE_BIN]
                .into_iter()
                .flat_map(all_actions)
                .chain(
                    [
                        ResourceKey::REGION,
                        ResourceKey::SENSOR,
                        ResourceKey::START_POINT,
                        ResourceKey::VEHICLE,
                    ]
                    .map(read),
                ),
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
                resources::ALL.into_iter().chain([WASTE_BIN]).collect(),
                declaration(),
            )],
        )
        .unwrap();
        assert_eq!(catalog.templates().len(), 4);
    }
}
