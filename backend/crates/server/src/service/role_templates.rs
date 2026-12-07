//! The core's role templates and the catalog built from them and the modules'.

use domain::{
    authorization::{Action, Permission, ResourceKey},
    role::{
        CoreTemplate, RoleTemplateCatalog, RoleTemplateCatalogError, RoleTemplateDeclaration,
        all_actions,
    },
};
use module_kit::module::Module;

pub fn core_declaration() -> RoleTemplateDeclaration {
    let full_access = [
        ResourceKey::SENSOR,
        ResourceKey::VEHICLE,
        ResourceKey::REGION,
        ResourceKey::USER,
        ResourceKey::ORGANIZATION,
        ResourceKey::ROLE,
        ResourceKey::PLUGIN,
        ResourceKey::START_POINT,
    ]
    .into_iter()
    .flat_map(all_actions)
    .chain([
        Permission::new(ResourceKey::SETTING, Action::Read),
        Permission::new(ResourceKey::SETTING, Action::Update),
    ]);
    let read_only = [
        ResourceKey::SENSOR,
        ResourceKey::VEHICLE,
        ResourceKey::REGION,
        ResourceKey::SETTING,
        ResourceKey::ORGANIZATION,
        ResourceKey::START_POINT,
    ]
    .map(|resource| Permission::new(resource, Action::Read));

    RoleTemplateDeclaration::new()
        .template(
            CoreTemplate::ADMINISTRATOR,
            "Administrator",
            "Voller Zugriff auf alle Ressourcen",
            full_access,
        )
        .template(
            CoreTemplate::OBSERVER,
            "Beobachter",
            "Lesender Zugriff auf alle fachlichen Ressourcen",
            read_only,
        )
        .template(
            CoreTemplate::SENSORS,
            "Sensorik",
            "Verwaltung der Sensorik",
            all_actions(ResourceKey::SENSOR),
        )
}

pub fn build_catalog(
    modules: &[Box<dyn Module>],
) -> Result<RoleTemplateCatalog, RoleTemplateCatalogError> {
    RoleTemplateCatalog::new(
        core_declaration(),
        modules
            .iter()
            .map(|m| (m.key(), m.resources().to_vec(), m.role_templates())),
    )
}

#[cfg(test)]
mod tests {
    use domain::module::ModuleKey;
    use module_kit::module::{ModuleBuildError, ModuleContext, ModuleRuntime};

    use super::*;

    struct Stub(RoleTemplateDeclaration);

    impl Module for Stub {
        fn kind(&self) -> domain::module::ModuleKind {
            domain::module::ModuleKind::Task { builds_on: None }
        }
        fn key(&self) -> ModuleKey {
            ModuleKey::new("alpha").unwrap()
        }
        fn default_enabled(&self) -> bool {
            false
        }
        fn openapi(&self) -> utoipa::openapi::OpenApi {
            utoipa::openapi::OpenApi::default()
        }
        fn role_templates(&self) -> RoleTemplateDeclaration {
            self.0.clone()
        }
        fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
            unreachable!("the catalog never builds a module")
        }
    }

    #[test]
    fn core_templates_name_only_core_resources() {
        let catalog = build_catalog(&[]).unwrap();
        for template in catalog.templates() {
            assert!(
                template
                    .permissions
                    .iter()
                    .all(|p| ResourceKey::CORE.contains(&p.resource)),
                "{} names a non-core resource",
                template.key.as_str()
            );
        }
    }

    #[test]
    fn the_core_declares_three_templates() {
        let catalog = build_catalog(&[]).unwrap();
        let keys: Vec<_> = catalog.templates().iter().map(|t| t.key.as_str()).collect();
        assert_eq!(keys, CoreTemplate::ALL);
    }

    #[test]
    fn a_bad_module_declaration_stops_the_start() {
        let modules: Vec<Box<dyn Module>> = vec![Box::new(Stub(
            RoleTemplateDeclaration::new().extend("nope", []),
        ))];
        assert!(matches!(
            build_catalog(&modules),
            Err(RoleTemplateCatalogError::UnknownTemplate { .. })
        ));
    }
}
