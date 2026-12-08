//! The core's role templates and the catalog built from them and the modules'.

use domain::{
    authorization::{Action, Permission, ResourceKey},
    module::ModuleKey,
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

/// A task's templates may name the resources of the inventory it builds on,
/// since its roles work on that inventory's objects.
pub fn build_catalog(
    modules: &[Box<dyn Module>],
) -> Result<RoleTemplateCatalog, RoleTemplateCatalogError> {
    let resources_of = |key: &ModuleKey| {
        modules
            .iter()
            .find(|m| &m.key() == key)
            .map(|m| m.resources().to_vec())
            .unwrap_or_default()
    };
    RoleTemplateCatalog::new(
        core_declaration(),
        modules.iter().map(|m| {
            let mut resources = m.resources().to_vec();
            if let Some(inventory) = m.kind().builds_on() {
                resources.extend(resources_of(inventory));
            }
            (m.key(), resources, m.role_templates())
        }),
    )
}

#[cfg(test)]
mod tests {
    use domain::module::ModuleKind;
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

    const ITEM: ResourceKey = ResourceKey::declare("stock_item");

    struct Keyed {
        key: &'static str,
        kind: ModuleKind,
        resources: &'static [ResourceKey],
        templates: RoleTemplateDeclaration,
    }

    impl Module for Keyed {
        fn kind(&self) -> ModuleKind {
            self.kind.clone()
        }
        fn key(&self) -> ModuleKey {
            ModuleKey::new(self.key).unwrap()
        }
        fn default_enabled(&self) -> bool {
            false
        }
        fn openapi(&self) -> utoipa::openapi::OpenApi {
            utoipa::openapi::OpenApi::default()
        }
        fn resources(&self) -> &'static [ResourceKey] {
            self.resources
        }
        fn role_templates(&self) -> RoleTemplateDeclaration {
            self.templates.clone()
        }
        fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
            unreachable!("the catalog never builds a module")
        }
    }

    fn modules(builds_on: Option<&str>) -> Vec<Box<dyn Module>> {
        vec![
            Box::new(Keyed {
                key: "stock",
                kind: ModuleKind::Inventory,
                resources: &[ITEM],
                templates: RoleTemplateDeclaration::new(),
            }),
            Box::new(Keyed {
                key: "chore",
                kind: ModuleKind::Task {
                    builds_on: builds_on.map(|key| ModuleKey::new(key).unwrap()),
                },
                resources: &[],
                templates: RoleTemplateDeclaration::new().template(
                    "crew",
                    "Crew",
                    "Arbeitet an Items",
                    all_actions(ITEM),
                ),
            }),
        ]
    }

    #[test]
    fn a_task_template_may_name_its_inventorys_resources() {
        let catalog = build_catalog(&modules(Some("stock"))).unwrap();
        assert_eq!(catalog.get("crew").unwrap().permissions.len(), 4);
    }

    #[test]
    fn a_template_may_not_name_another_modules_resources() {
        assert!(matches!(
            build_catalog(&modules(None)),
            Err(RoleTemplateCatalogError::ForeignResource { .. })
        ));
    }
}
