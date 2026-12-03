//! The crate graph keeps modules apart: a module crate reaches the core only
//! through `domain` and `module-kit`, never another module, and the core
//! reaches no module. Membership comes from the manifest path
//! (`crates/modules/<module>/…`), so a new module is covered without touching
//! this file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use serde_json::Value;

const CORE_RUNTIME: &[&str] = &["server", "app", "testkit"];
const CORE: &[&str] = &["domain", "module-kit", "server", "testkit"];

struct Package {
    name: String,
    /// The path segment after `crates/modules/`.
    module: Option<String>,
    harness: bool,
    declared: BTreeSet<String>,
}

struct Workspace {
    packages: BTreeMap<String, Package>,
    /// Package id to (dependency id, the dependency is dev-only).
    edges: BTreeMap<String, Vec<(String, bool)>>,
}

impl Workspace {
    fn load() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let output =
            Command::new(std::env::var("CARGO").unwrap_or_else(|_| env!("CARGO").to_owned()))
                .args([
                    "metadata",
                    "--format-version",
                    "1",
                    "--locked",
                    "--all-features",
                ])
                .arg("--manifest-path")
                .arg(root.join("Cargo.toml"))
                .output()
                .expect("cargo metadata runs");
        assert!(
            output.status.success(),
            "cargo metadata failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let metadata: Value =
            serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON");

        let workspace_root = Path::new(
            metadata["workspace_root"]
                .as_str()
                .expect("metadata names the workspace root"),
        );
        let members: BTreeSet<&str> = metadata["workspace_members"]
            .as_array()
            .expect("metadata lists the workspace members")
            .iter()
            .filter_map(Value::as_str)
            .collect();

        let packages = metadata["packages"]
            .as_array()
            .expect("metadata lists the packages")
            .iter()
            .filter(|package| members.contains(package["id"].as_str().unwrap_or_default()))
            .map(|package| {
                let manifest = Path::new(
                    package["manifest_path"]
                        .as_str()
                        .expect("package has a manifest path"),
                );
                let relative: Vec<String> = manifest
                    .strip_prefix(workspace_root)
                    .expect("workspace member lies below the workspace root")
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                let module = match relative.as_slice() {
                    [crates, modules, module, ..] if crates == "crates" && modules == "modules" => {
                        Some(module.clone())
                    }
                    _ => None,
                };
                let declared = package["dependencies"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|dep| dep["name"].as_str().map(str::to_owned))
                    .collect();
                let id = package["id"]
                    .as_str()
                    .expect("package has an id")
                    .to_owned();
                (
                    id,
                    Package {
                        name: package["name"]
                            .as_str()
                            .expect("package has a name")
                            .to_owned(),
                        module,
                        harness: package["metadata"]["geco"]["role"] == "harness",
                        declared,
                    },
                )
            })
            .collect();

        let edges = metadata["resolve"]["nodes"]
            .as_array()
            .expect("metadata carries the resolved graph")
            .iter()
            .map(|node| {
                let deps = node["deps"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|dep| {
                        let dev_only = dep["dep_kinds"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .all(|kind| kind["kind"] == "dev");
                        (
                            dep["pkg"]
                                .as_str()
                                .expect("dep has a package id")
                                .to_owned(),
                            dev_only,
                        )
                    })
                    .collect();
                (
                    node["id"].as_str().expect("node has an id").to_owned(),
                    deps,
                )
            })
            .collect();

        Self { packages, edges }
    }

    /// Workspace packages `start` reaches over normal, build and dev edges.
    /// Past the first hop dev edges are not followed: cargo never builds the
    /// dev-dependencies of a dependency.
    fn reached_from(&self, start: &str) -> Vec<&Package> {
        let mut seen = BTreeSet::from([start]);
        let mut queue = vec![start];
        while let Some(id) = queue.pop() {
            for (dep, dev_only) in self.edges.get(id).into_iter().flatten() {
                if (id == start || !dev_only) && seen.insert(dep.as_str()) {
                    queue.push(dep.as_str());
                }
            }
        }
        seen.remove(start);
        seen.iter()
            .filter_map(|id| self.packages.get(*id))
            .collect()
    }

    fn module_packages(&self) -> Vec<(&String, &Package)> {
        let packages: Vec<_> = self
            .packages
            .iter()
            .filter(|(_, package)| package.module.is_some())
            .collect();
        assert!(!packages.is_empty(), "no package under crates/modules/");
        packages
    }

    fn id_of(&self, name: &str) -> &String {
        self.packages
            .iter()
            .find(|(_, package)| package.name == name)
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("workspace has no package {name}"))
    }
}

fn assert_none(violations: Vec<String>, what: &str) {
    assert!(violations.is_empty(), "{what}:\n{}", violations.join("\n"));
}

#[test]
fn module_crates_reach_no_core_runtime() {
    let workspace = Workspace::load();
    let violations = workspace
        .module_packages()
        .into_iter()
        .filter(|(_, package)| !package.harness)
        .flat_map(|(id, package)| {
            workspace
                .reached_from(id)
                .into_iter()
                .filter(|reached| CORE_RUNTIME.contains(&reached.name.as_str()))
                .map(|reached| format!("{} reaches {}", package.name, reached.name))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_none(
        violations,
        "module crates may use the core only through domain and module-kit",
    );
}

#[test]
fn module_crates_reach_no_other_module() {
    let workspace = Workspace::load();
    let violations = workspace
        .module_packages()
        .into_iter()
        .filter(|(_, package)| !package.harness)
        .flat_map(|(id, package)| {
            workspace
                .reached_from(id)
                .into_iter()
                .filter(|reached| reached.module.is_some() && reached.module != package.module)
                .map(|reached| format!("{} reaches {}", package.name, reached.name))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_none(violations, "a module crate reaches another module");
}

#[test]
fn core_crates_reach_no_module() {
    let workspace = Workspace::load();
    let violations = CORE
        .iter()
        .flat_map(|name| {
            workspace
                .reached_from(workspace.id_of(name))
                .into_iter()
                .filter(|reached| reached.module.is_some())
                .map(|reached| format!("{name} reaches {}", reached.name))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_none(violations, "a core crate reaches a module");
}

#[test]
fn every_harness_crate_is_marked() {
    let workspace = Workspace::load();
    let violations = workspace
        .module_packages()
        .into_iter()
        .filter(|(_, package)| package.declared.contains("testkit") && !package.harness)
        .map(|(_, package)| {
            format!(
                "{} depends on testkit without [package.metadata.geco] role = \"harness\"",
                package.name
            )
        })
        .collect();
    assert_none(violations, "unmarked harness crates");
}

#[test]
fn no_shipped_crate_depends_on_a_harness_crate() {
    let workspace = Workspace::load();
    let violations = workspace
        .packages
        .iter()
        .filter(|(_, package)| !package.harness)
        .flat_map(|(id, package)| {
            workspace.edges[id]
                .iter()
                .filter(|(_, dev_only)| !dev_only)
                .filter_map(|(dep, _)| workspace.packages.get(dep))
                .filter(|dep| dep.harness)
                .map(|dep| format!("{} depends on harness crate {}", package.name, dep.name))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_none(violations, "a non-harness crate depends on a harness crate");
}
