use domain::{
    authorization::{Action, Permission},
    role::{CoreTemplate, RoleTemplateDeclaration, all_actions},
};

use crate::resources::WASTE_BIN;

pub fn declaration() -> RoleTemplateDeclaration {
    RoleTemplateDeclaration::new()
        .extend(CoreTemplate::ADMINISTRATOR, all_actions(WASTE_BIN))
        .extend(
            CoreTemplate::OBSERVER,
            [Permission::new(WASTE_BIN, Action::Read)],
        )
}

#[cfg(test)]
mod tests {
    use domain::role::{RoleTemplateCatalog, RoleTemplateDeclaration};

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
            [(crate::key(), resources::ALL.to_vec(), declaration())],
        )
        .unwrap();
        let admin = catalog.get(CoreTemplate::ADMINISTRATOR).unwrap();
        assert_eq!(admin.permissions.len(), 4);
        let observer = catalog.get(CoreTemplate::OBSERVER).unwrap();
        assert_eq!(
            observer.permissions.iter().collect::<Vec<_>>(),
            [&Permission::new(WASTE_BIN, Action::Read)]
        );
    }
}
