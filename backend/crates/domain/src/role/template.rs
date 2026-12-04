//! Role templates a build ships: the core's three and what modules add.
//!
//! Modules declare templates and extensions of core templates; the catalog
//! merges them once at startup and rejects anything that crosses a boundary.

use std::collections::BTreeSet;

use crate::{
    authorization::{Action, Permission, ResourceKey},
    module::ModuleKey,
    role::{RoleDescription, RoleName, RoleTemplateKey},
    shared::error::ValidationError,
};

const CORE_OWNER: &str = "core";

pub struct CoreTemplate;

impl CoreTemplate {
    pub const ADMINISTRATOR: &'static str = "administrator";
    pub const OBSERVER: &'static str = "observer";
    pub const SENSORS: &'static str = "sensors";
    pub const ALL: [&'static str; 3] = [Self::ADMINISTRATOR, Self::OBSERVER, Self::SENSORS];
}

pub fn all_actions(resource: ResourceKey) -> [Permission; 4] {
    Action::ALL.map(|action| Permission::new(resource, action))
}

#[derive(Debug, Clone)]
pub struct TemplateSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Clone)]
pub struct TemplateExtension {
    pub template: &'static str,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Clone, Default)]
pub struct RoleTemplateDeclaration {
    pub templates: Vec<TemplateSpec>,
    pub extensions: Vec<TemplateExtension>,
}

impl RoleTemplateDeclaration {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn template(
        mut self,
        key: &'static str,
        name: &'static str,
        description: &'static str,
        permissions: impl IntoIterator<Item = Permission>,
    ) -> Self {
        self.templates.push(TemplateSpec {
            key,
            name,
            description,
            permissions: permissions.into_iter().collect(),
        });
        self
    }

    pub fn extend(
        mut self,
        template: &'static str,
        permissions: impl IntoIterator<Item = Permission>,
    ) -> Self {
        self.extensions.push(TemplateExtension {
            template,
            permissions: permissions.into_iter().collect(),
        });
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeclaredTemplate {
    pub key: RoleTemplateKey,
    pub name: RoleName,
    pub description: Option<RoleDescription>,
    pub permissions: BTreeSet<Permission>,
    /// `None` means the core.
    pub owner: Option<ModuleKey>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum RoleTemplateCatalogError {
    #[error("role template '{0}' is declared twice")]
    DuplicateKey(String),
    #[error("role template name '{0}' is used twice")]
    DuplicateName(String),
    #[error("module '{module}' extends unknown role template '{template}'")]
    UnknownTemplate { module: String, template: String },
    #[error("module '{module}' extends '{template}', which is not a core template")]
    NotACoreTemplate { module: String, template: String },
    #[error("role template '{template}' of '{owner}' names foreign resource '{resource}'")]
    ForeignResource {
        owner: String,
        template: String,
        resource: String,
    },
    #[error(transparent)]
    Invalid(#[from] ValidationError),
}

#[derive(Debug, Clone, PartialEq)]
pub struct RoleTemplateCatalog {
    templates: Vec<DeclaredTemplate>,
}

impl RoleTemplateCatalog {
    pub fn new(
        core: RoleTemplateDeclaration,
        modules: impl IntoIterator<Item = (ModuleKey, Vec<ResourceKey>, RoleTemplateDeclaration)>,
    ) -> Result<Self, RoleTemplateCatalogError> {
        let mut catalog = Self {
            templates: Vec::new(),
        };
        catalog.add_templates(None, &ResourceKey::CORE, core.templates)?;

        let modules: Vec<_> = modules.into_iter().collect();
        for (module, own, declaration) in &modules {
            let allowed: Vec<ResourceKey> = ResourceKey::CORE
                .iter()
                .chain(own.iter())
                .copied()
                .collect();
            catalog.add_templates(Some(module), &allowed, declaration.templates.clone())?;
        }
        for (module, own, declaration) in modules {
            for extension in declaration.extensions {
                catalog.extend(&module, own.as_slice(), extension)?;
            }
        }
        Ok(catalog)
    }

    pub fn templates(&self) -> &[DeclaredTemplate] {
        &self.templates
    }

    pub fn is_declared(&self, key: &RoleTemplateKey) -> bool {
        self.get(key.as_str()).is_some()
    }

    pub fn get(&self, key: &str) -> Option<&DeclaredTemplate> {
        self.templates.iter().find(|t| t.key.as_str() == key)
    }

    fn add_templates(
        &mut self,
        owner: Option<&ModuleKey>,
        allowed: &[ResourceKey],
        specs: Vec<TemplateSpec>,
    ) -> Result<(), RoleTemplateCatalogError> {
        for spec in specs {
            ensure_resources(owner, spec.key, allowed, &spec.permissions)?;
            let key = RoleTemplateKey::new(spec.key)?;
            let name = RoleName::new(spec.name)?;
            let description = Some(RoleDescription::new(spec.description)?);
            if self.templates.iter().any(|t| t.key == key) {
                return Err(RoleTemplateCatalogError::DuplicateKey(
                    key.as_str().to_string(),
                ));
            }
            if self.templates.iter().any(|t| t.name == name) {
                return Err(RoleTemplateCatalogError::DuplicateName(
                    name.as_str().to_string(),
                ));
            }
            self.templates.push(DeclaredTemplate {
                key,
                name,
                description,
                permissions: spec.permissions.into_iter().collect(),
                owner: owner.cloned(),
            });
        }
        Ok(())
    }

    fn extend(
        &mut self,
        module: &ModuleKey,
        own: &[ResourceKey],
        extension: TemplateExtension,
    ) -> Result<(), RoleTemplateCatalogError> {
        let target = self
            .templates
            .iter_mut()
            .find(|t| t.key.as_str() == extension.template)
            .ok_or_else(|| RoleTemplateCatalogError::UnknownTemplate {
                module: module.to_string(),
                template: extension.template.to_string(),
            })?;
        if target.owner.is_some() {
            return Err(RoleTemplateCatalogError::NotACoreTemplate {
                module: module.to_string(),
                template: extension.template.to_string(),
            });
        }
        ensure_resources(
            Some(module),
            extension.template,
            own,
            &extension.permissions,
        )?;
        target.permissions.extend(extension.permissions);
        Ok(())
    }
}

fn ensure_resources(
    owner: Option<&ModuleKey>,
    template: &str,
    allowed: &[ResourceKey],
    permissions: &[Permission],
) -> Result<(), RoleTemplateCatalogError> {
    match permissions.iter().find(|p| !allowed.contains(&p.resource)) {
        None => Ok(()),
        Some(p) => Err(RoleTemplateCatalogError::ForeignResource {
            owner: owner.map_or(CORE_OWNER, ModuleKey::as_str).to_string(),
            template: template.to_string(),
            resource: p.resource.to_string(),
        }),
    }
}

/// What reconciling one declared template means for its stored row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateChange {
    Create,
    Extend {
        previous: BTreeSet<String>,
        next: BTreeSet<String>,
    },
    Unchanged,
}

impl TemplateChange {
    /// Compares permission strings, so a stored permission of a resource no
    /// registered module declares any more survives in `next`.
    pub fn between(stored: Option<&BTreeSet<String>>, declared: &BTreeSet<Permission>) -> Self {
        let Some(stored) = stored else {
            return Self::Create;
        };
        let declared: BTreeSet<String> = declared.iter().map(Permission::to_string).collect();
        if declared.is_subset(stored) {
            return Self::Unchanged;
        }
        Self::Extend {
            previous: stored.clone(),
            next: stored.union(&declared).cloned().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THING: ResourceKey = ResourceKey::declare("thing");
    const OTHER: ResourceKey = ResourceKey::declare("other");

    fn perm(resource: ResourceKey, action: Action) -> Permission {
        Permission::new(resource, action)
    }

    fn alpha() -> ModuleKey {
        ModuleKey::new("alpha").unwrap()
    }

    fn beta() -> ModuleKey {
        ModuleKey::new("beta").unwrap()
    }

    fn core() -> RoleTemplateDeclaration {
        RoleTemplateDeclaration::new().template(
            CoreTemplate::ADMINISTRATOR,
            "Administrator",
            "Everything",
            all_actions(ResourceKey::SENSOR),
        )
    }

    fn strings(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn extensions_merge_into_the_core_template() {
        let ext = RoleTemplateDeclaration::new()
            .extend(CoreTemplate::ADMINISTRATOR, [perm(THING, Action::Read)]);
        let catalog = RoleTemplateCatalog::new(core(), [(alpha(), vec![THING], ext)]).unwrap();
        let admin = catalog.get("administrator").unwrap();
        let mut expected: BTreeSet<Permission> = all_actions(ResourceKey::SENSOR).into();
        expected.insert(perm(THING, Action::Read));
        assert_eq!(admin.permissions, expected);
        assert_eq!(admin.owner, None);
    }

    #[test]
    fn a_module_template_is_owned_by_its_module() {
        let decl = RoleTemplateDeclaration::new().template(
            "collector",
            "Collector",
            "Collects things",
            [perm(THING, Action::Read)],
        );
        let catalog = RoleTemplateCatalog::new(core(), [(alpha(), vec![THING], decl)]).unwrap();
        assert_eq!(catalog.get("collector").unwrap().owner, Some(alpha()));
        assert!(catalog.is_declared(&RoleTemplateKey::new("collector").unwrap()));
        assert_eq!(catalog.templates().len(), 2);
    }

    #[test]
    fn a_key_declared_twice_is_refused() {
        let decl = RoleTemplateDeclaration::new()
            .template("x", "One", "d", [])
            .template("x", "Two", "d", []);
        let err = RoleTemplateCatalog::new(core(), [(alpha(), vec![], decl)]).unwrap_err();
        assert_eq!(err, RoleTemplateCatalogError::DuplicateKey("x".into()));
    }

    #[test]
    fn a_name_declared_twice_is_refused() {
        let decl = RoleTemplateDeclaration::new()
            .template("x", "X", "d", [])
            .template("y", "X", "d", []);
        let err = RoleTemplateCatalog::new(core(), [(alpha(), vec![], decl)]).unwrap_err();
        assert_eq!(err, RoleTemplateCatalogError::DuplicateName("X".into()));
    }

    #[test]
    fn extending_an_unknown_template_is_refused() {
        let ext = RoleTemplateDeclaration::new().extend("missing", [perm(THING, Action::Read)]);
        let err = RoleTemplateCatalog::new(core(), [(alpha(), vec![THING], ext)]).unwrap_err();
        assert!(matches!(
            err,
            RoleTemplateCatalogError::UnknownTemplate { .. }
        ));
    }

    #[test]
    fn extending_a_module_template_is_refused() {
        let own = RoleTemplateDeclaration::new().template("a", "A", "d", []);
        let ext = RoleTemplateDeclaration::new().extend("a", [perm(OTHER, Action::Read)]);
        let err = RoleTemplateCatalog::new(
            core(),
            [(alpha(), vec![THING], own), (beta(), vec![OTHER], ext)],
        )
        .unwrap_err();
        assert!(matches!(
            err,
            RoleTemplateCatalogError::NotACoreTemplate { .. }
        ));
    }

    #[test]
    fn a_core_template_with_a_module_resource_is_refused() {
        let core = RoleTemplateDeclaration::new().template(
            CoreTemplate::ADMINISTRATOR,
            "Administrator",
            "d",
            [perm(THING, Action::Read)],
        );
        let err = RoleTemplateCatalog::new(core, []).unwrap_err();
        assert!(matches!(
            err,
            RoleTemplateCatalogError::ForeignResource { ref owner, .. } if owner == "core"
        ));
    }

    #[test]
    fn an_extension_with_a_core_resource_is_refused() {
        let ext = RoleTemplateDeclaration::new().extend(
            CoreTemplate::ADMINISTRATOR,
            [perm(ResourceKey::SENSOR, Action::Read)],
        );
        let err = RoleTemplateCatalog::new(core(), [(alpha(), vec![THING], ext)]).unwrap_err();
        assert!(matches!(
            err,
            RoleTemplateCatalogError::ForeignResource { .. }
        ));
    }

    #[test]
    fn a_module_template_may_name_core_resources() {
        let decl = RoleTemplateDeclaration::new().template(
            "mixed",
            "Mixed",
            "d",
            [
                perm(ResourceKey::SENSOR, Action::Read),
                perm(THING, Action::Read),
            ],
        );
        assert!(RoleTemplateCatalog::new(core(), [(alpha(), vec![THING], decl)]).is_ok());
    }

    #[test]
    fn a_module_template_with_another_modules_resource_is_refused() {
        let decl =
            RoleTemplateDeclaration::new().template("t", "T", "d", [perm(OTHER, Action::Read)]);
        let err = RoleTemplateCatalog::new(core(), [(alpha(), vec![THING], decl)]).unwrap_err();
        assert!(matches!(
            err,
            RoleTemplateCatalogError::ForeignResource { .. }
        ));
    }

    #[test]
    fn an_invalid_key_is_refused() {
        let decl = RoleTemplateDeclaration::new().template("", "Name", "d", []);
        let err = RoleTemplateCatalog::new(core(), [(alpha(), vec![], decl)]).unwrap_err();
        assert!(matches!(err, RoleTemplateCatalogError::Invalid(_)));
    }

    #[test]
    fn change_is_create_without_a_stored_row() {
        let declared = BTreeSet::from([perm(ResourceKey::SENSOR, Action::Read)]);
        assert_eq!(
            TemplateChange::between(None, &declared),
            TemplateChange::Create
        );
    }

    #[test]
    fn change_is_unchanged_when_stored_covers_declared() {
        let stored = strings(&["sensor:read", "old:read"]);
        let declared = BTreeSet::from([perm(ResourceKey::SENSOR, Action::Read)]);
        assert_eq!(
            TemplateChange::between(Some(&stored), &declared),
            TemplateChange::Unchanged
        );
    }

    #[test]
    fn change_extends_with_the_union() {
        let stored = strings(&["old:read", "sensor:read"]);
        let declared = BTreeSet::from([
            perm(ResourceKey::SENSOR, Action::Read),
            perm(ResourceKey::SENSOR, Action::Update),
        ]);
        assert_eq!(
            TemplateChange::between(Some(&stored), &declared),
            TemplateChange::Extend {
                previous: stored.clone(),
                next: strings(&["old:read", "sensor:read", "sensor:update"]),
            }
        );
    }
}
