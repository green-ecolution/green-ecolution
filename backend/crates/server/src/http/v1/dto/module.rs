use std::collections::BTreeMap;

use domain::module::{ModuleKey, ModuleKind, ResolvedModule};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::service::module_activation_service::ModuleActivationService;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModuleKindDto {
    /// Holds the data other modules build on.
    Inventory,
    /// Works on an inventory.
    Task,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ModuleSummary {
    pub key: String,
    pub kind: ModuleKindDto,
    /// The inventory a task builds on.
    pub builds_on: Option<String>,
}

impl ModuleSummary {
    pub fn of(service: &ModuleActivationService, key: &ModuleKey) -> Self {
        let kind = service.kind_of(key).unwrap_or(&ModuleKind::Inventory);
        Self {
            key: key.to_string(),
            kind: match kind {
                ModuleKind::Inventory => ModuleKindDto::Inventory,
                ModuleKind::Task { .. } => ModuleKindDto::Task,
            },
            builds_on: kind.builds_on().map(ToString::to_string),
        }
    }
}

fn names(keys: &std::collections::BTreeSet<ModuleKey>) -> Vec<String> {
    keys.iter().map(ToString::to_string).collect()
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ModuleListResponse {
    /// Modules released in at least one organization the caller works in.
    pub modules: Vec<ModuleSummary>,
    /// One entry per organization the caller works in.
    pub organizations: Vec<OrganizationModulesEntry>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OrganizationModulesEntry {
    pub organization_id: Uuid,
    pub active: Vec<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OrganizationModuleResponse {
    pub key: String,
    pub kind: ModuleKindDto,
    pub builds_on: Option<String>,
    /// Effective: on by its own switch or because an active task needs it.
    pub enabled: bool,
    /// The organization's own switch, without what tasks add.
    pub own_enabled: bool,
    /// Active tasks that keep this inventory on.
    pub required_by: Vec<String>,
    /// The organization switches this module itself. Sub-organizations
    /// follow their tenant and report `false`.
    pub switchable: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OrganizationModulesResponse {
    pub modules: Vec<OrganizationModuleResponse>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct OrganizationModulesUpdateRequest {
    /// `true` switches a released module on, `false` off; an absent key
    /// stays as it is.
    #[serde(default)]
    pub modules: BTreeMap<String, bool>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ModuleReleaseResponse {
    pub key: String,
    /// Effective: released by the root or because a released task needs it.
    pub released: bool,
    /// The root's own release, without what tasks add.
    pub own_released: bool,
    /// Released tasks that keep this inventory released.
    pub required_by: Vec<String>,
    /// The tenant's own switch; kept while the module is locked.
    pub enabled: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TenantModuleReleasesResponse {
    pub organization_id: Uuid,
    pub modules: Vec<ModuleReleaseResponse>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ModuleReleasesResponse {
    /// Every module this instance ships.
    pub modules: Vec<ModuleSummary>,
    pub tenants: Vec<TenantModuleReleasesResponse>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ModuleReleasesUpdateRequest {
    /// `true` releases a module for the tenant, `false` locks it; an absent
    /// key stays as it is.
    #[serde(default)]
    pub modules: BTreeMap<String, bool>,
}

impl TenantModuleReleasesResponse {
    pub fn build(tenant: Uuid, resolved: &BTreeMap<ModuleKey, ResolvedModule>) -> Self {
        Self {
            organization_id: tenant,
            modules: resolved
                .iter()
                .map(|(key, module)| ModuleReleaseResponse {
                    key: key.to_string(),
                    released: module.effective.released,
                    own_released: module.own.released,
                    required_by: names(&module.required_by_released),
                    enabled: module.effective.enabled,
                })
                .collect(),
        }
    }
}

impl OrganizationModulesResponse {
    /// Lists effectively released modules only; a locked one is absent.
    pub fn build(
        service: &ModuleActivationService,
        resolved: &BTreeMap<ModuleKey, ResolvedModule>,
        switchable: bool,
    ) -> Self {
        let modules = resolved
            .iter()
            .filter(|(_, module)| module.effective.released)
            .map(|(key, module)| {
                let summary = ModuleSummary::of(service, key);
                OrganizationModuleResponse {
                    key: summary.key,
                    kind: summary.kind,
                    builds_on: summary.builds_on,
                    enabled: module.effective.enabled,
                    own_enabled: module.own.enabled,
                    required_by: names(&module.required_by_active),
                    switchable,
                }
            })
            .collect();
        Self { modules }
    }
}
