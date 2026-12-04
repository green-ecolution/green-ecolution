use domain::{
    authorization::{Action, Permission, ResourceKey},
    role::{CoreTemplate, RoleTemplateDeclaration, all_actions},
};

use crate::resources::{COLLECTION_PLAN, WASTE_BIN};

pub fn declaration() -> RoleTemplateDeclaration {
    let read = |resource| Permission::new(resource, Action::Read);
    RoleTemplateDeclaration::new()
        .extend(
            CoreTemplate::ADMINISTRATOR,
            [WASTE_BIN, COLLECTION_PLAN]
                .into_iter()
                .flat_map(all_actions),
        )
        .extend(
            CoreTemplate::OBSERVER,
            [WASTE_BIN, COLLECTION_PLAN].map(read),
        )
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
    use domain::{
        module::ModuleKey,
        role::{RoleTemplateCatalog, RoleTemplateDeclaration},
    };

    use super::*;
    use crate::resources;

    #[test]
    fn declaration_fits_the_catalog() {
        let core = CoreTemplate::ALL
            .into_iter()
            .zip(["Eins", "Zwei", "Drei"])
            .fold(RoleTemplateDeclaration::new(), |d, (key, name)| {
                d.template(key, name, "Stub", [])
            });
        let catalog = RoleTemplateCatalog::new(
            core,
            [(
                ModuleKey::new("waste").unwrap(),
                resources::ALL.to_vec(),
                declaration(),
            )],
        )
        .unwrap();
        assert_eq!(catalog.templates().len(), 4);
    }
}
