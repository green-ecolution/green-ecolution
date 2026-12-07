use std::collections::BTreeMap;

use include_dir::{Dir, include_dir};
pub(crate) use module_kit::seeds::{Seed, SeedSetupError, seeds_from_dir};
use sqlx::{Executor, PgPool};

use crate::module::Module;

static CORE: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/seeds");

const CORE_OWNER: &str = "core";

/// The core's and every module's seeds in one list sorted by name, so a
/// module seed may run before a core one. The owner is `"core"` or the module
/// key.
pub fn merged_seeds(modules: &[Box<dyn Module>]) -> Result<Vec<(String, Seed)>, SeedSetupError> {
    merged_from(seeds_from_dir(&CORE)?, modules)
}

fn merged_from(
    core: Vec<Seed>,
    modules: &[Box<dyn Module>],
) -> Result<Vec<(String, Seed)>, SeedSetupError> {
    let mut owned: Vec<(String, Seed)> = core
        .into_iter()
        .map(|seed| (CORE_OWNER.to_string(), seed))
        .collect();
    for module in modules {
        let owner = module.key().to_string();
        owned.extend(
            module
                .seeds()?
                .into_iter()
                .map(|seed| (owner.clone(), seed)),
        );
    }
    let mut by_name: BTreeMap<&'static str, (String, Seed)> = BTreeMap::new();
    for (owner, seed) in owned {
        if let Some((first, _)) = by_name.get(seed.name) {
            return Err(SeedSetupError::DuplicateName {
                name: seed.name.to_string(),
                first: first.clone(),
                second: owner,
            });
        }
        by_name.insert(seed.name, (owner, seed));
    }
    Ok(by_name.into_values().collect())
}

/// Applies every seed in ascending name order and returns how many ran.
pub async fn run_seeds(pool: &PgPool, seeds: &[(String, Seed)]) -> Result<usize, sqlx::Error> {
    for (owner, seed) in seeds {
        println!("Applying seed: {} ({owner})", seed.name);
        pool.execute(seed.up).await?;
    }
    Ok(seeds.len())
}

/// Reverts in descending name order so dependent rows go before their
/// parents; seeds without a down file are skipped.
pub async fn run_seed_downs(pool: &PgPool, seeds: &[(String, Seed)]) -> Result<usize, sqlx::Error> {
    let mut count = 0;
    for (owner, seed) in seeds.iter().rev() {
        let Some(down) = seed.down else { continue };
        println!("Reverting seed: {} ({owner})", seed.name);
        pool.execute(down).await?;
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use include_dir::{Dir, DirEntry, File};
    use module_kit::module::{Module, ModuleBuildError, ModuleContext, ModuleRuntime};

    static CORE_DIR: Dir<'static> =
        Dir::new("", &[DirEntry::File(File::new("01_org.sql", b"SELECT 1;"))]);
    static CORE_DEMO: Dir<'static> = Dir::new(
        "",
        &[DirEntry::File(File::new("99_demo.sql", b"SELECT 1;"))],
    );
    static MODULE_DIR: Dir<'static> = Dir::new(
        "",
        &[
            DirEntry::File(File::new("02_things.sql", b"SELECT 2;")),
            DirEntry::File(File::new("00_x.sql", b"SELECT 0;")),
        ],
    );

    struct SeedModule {
        key: &'static str,
        dir: &'static Dir<'static>,
    }

    impl Module for SeedModule {
        fn kind(&self) -> domain::module::ModuleKind {
            domain::module::ModuleKind::Task { builds_on: None }
        }
        fn key(&self) -> domain::module::ModuleKey {
            domain::module::ModuleKey::new(self.key).unwrap()
        }
        fn default_enabled(&self) -> bool {
            false
        }
        fn openapi(&self) -> utoipa::openapi::OpenApi {
            utoipa::openapi::OpenApiBuilder::new().build()
        }
        fn seeds(&self) -> Result<Vec<Seed>, SeedSetupError> {
            seeds_from_dir(self.dir)
        }
        fn build(&self, _ctx: ModuleContext) -> Result<ModuleRuntime, ModuleBuildError> {
            unreachable!("seed tests never build a module")
        }
    }

    #[test]
    fn merged_seeds_sort_core_and_modules_by_name() {
        let modules: Vec<Box<dyn Module>> = vec![Box::new(SeedModule {
            key: "things",
            dir: &MODULE_DIR,
        })];
        let merged = merged_from(seeds_from_dir(&CORE_DIR).unwrap(), &modules).unwrap();
        let order: Vec<_> = merged.iter().map(|(_, s)| s.name).collect();
        assert_eq!(order, ["00_x", "01_org", "02_things"]);
        assert_eq!(merged[0].0, "things");
        assert_eq!(merged[1].0, "core");
    }

    #[test]
    fn duplicate_seed_names_are_rejected() {
        let modules: Vec<Box<dyn Module>> = vec![Box::new(SeedModule {
            key: "other",
            dir: &CORE_DEMO,
        })];
        let err = merged_from(seeds_from_dir(&CORE_DEMO).unwrap(), &modules).unwrap_err();
        assert!(matches!(
            err,
            SeedSetupError::DuplicateName { ref name, ref first, ref second }
                if name == "99_demo" && first == "core" && second == "other"
        ));
    }
}
