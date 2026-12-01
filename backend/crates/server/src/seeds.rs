use std::collections::BTreeMap;

use include_dir::{Dir, include_dir};
use sqlx::{Executor, PgPool};

use crate::module::Module;

static CORE: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/seeds");

const CORE_OWNER: &str = "core";

/// One SQL file of dev/demo data. Names carry a number prefix and are unique
/// across the core and all modules, so one sorted list decides the order.
#[derive(Debug, Clone)]
pub struct Seed {
    pub name: &'static str,
    pub up: &'static str,
    pub down: Option<&'static str>,
}

#[derive(Debug, thiserror::Error)]
pub enum SeedSetupError {
    #[error("seed {name} exists in both {first} and {second}")]
    DuplicateName {
        name: String,
        first: String,
        second: String,
    },
    #[error("seed file {file} is not valid utf-8")]
    NotUtf8 { file: String },
    #[error("seed {name}.down.sql has no {name}.sql to undo")]
    DownWithoutUp { name: String },
}

/// Pairs `NAME.sql` with `NAME.down.sql`.
pub fn seeds_from_dir(dir: &'static Dir<'static>) -> Result<Vec<Seed>, SeedSetupError> {
    let mut ups: BTreeMap<&'static str, &'static str> = BTreeMap::new();
    let mut downs: BTreeMap<&'static str, &'static str> = BTreeMap::new();
    for file in dir.files() {
        let Some(file_name) = file.path().file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let (name, target) = if let Some(name) = file_name.strip_suffix(".down.sql") {
            (name, &mut downs)
        } else if let Some(name) = file_name.strip_suffix(".sql") {
            (name, &mut ups)
        } else {
            // include_dir! embeds editor and OS leftovers (.DS_Store, swap files) too.
            continue;
        };
        let Some(contents) = file.contents_utf8() else {
            return Err(SeedSetupError::NotUtf8 {
                file: file_name.to_string(),
            });
        };
        target.insert(name, contents);
    }
    if let Some(name) = downs.keys().find(|name| !ups.contains_key(*name)) {
        return Err(SeedSetupError::DownWithoutUp {
            name: name.to_string(),
        });
    }
    Ok(ups
        .into_iter()
        .map(|(name, up)| Seed {
            name,
            up,
            down: downs.get(name).copied(),
        })
        .collect())
}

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
    use crate::module::{Module, ModuleBuildError, ModuleContext, ModuleRuntime};
    use include_dir::{Dir, DirEntry, File};

    static PAIRED: Dir<'static> = Dir::new(
        "",
        &[
            DirEntry::File(File::new("02_b.sql", b"SELECT 2;")),
            DirEntry::File(File::new("01_a.down.sql", b"SELECT -1;")),
            DirEntry::File(File::new("01_a.sql", b"SELECT 1;")),
        ],
    );
    static ORPHAN: Dir<'static> = Dir::new(
        "",
        &[DirEntry::File(File::new("01_a.down.sql", b"SELECT -1;"))],
    );
    static WITH_LEFTOVERS: Dir<'static> = Dir::new(
        "",
        &[
            DirEntry::File(File::new(".DS_Store", &[0xff, 0xfe, 0x00])),
            DirEntry::File(File::new("01_a.sql", b"SELECT 1;")),
        ],
    );
    static BROKEN_SEED: Dir<'static> = Dir::new(
        "",
        &[DirEntry::File(File::new("01_a.sql", &[0xff, 0xfe, 0x00]))],
    );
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
    fn seeds_pair_up_and_down_by_name() {
        let mut seeds = seeds_from_dir(&PAIRED).unwrap();
        seeds.sort_by_key(|s| s.name);
        assert_eq!(seeds.len(), 2);
        assert_eq!(seeds[0].name, "01_a");
        assert_eq!(seeds[0].up, "SELECT 1;");
        assert_eq!(seeds[0].down, Some("SELECT -1;"));
        assert_eq!(seeds[1].name, "02_b");
        assert_eq!(seeds[1].down, None);
    }

    #[test]
    fn down_without_up_is_rejected() {
        let err = seeds_from_dir(&ORPHAN).unwrap_err();
        assert!(matches!(err, SeedSetupError::DownWithoutUp { ref name } if name == "01_a"));
    }

    #[test]
    fn files_that_are_no_seeds_are_ignored_even_when_binary() {
        let seeds = seeds_from_dir(&WITH_LEFTOVERS).unwrap();
        assert_eq!(seeds.len(), 1);
        assert_eq!(seeds[0].name, "01_a");
    }

    #[test]
    fn a_seed_that_is_not_utf8_is_rejected() {
        let err = seeds_from_dir(&BROKEN_SEED).unwrap_err();
        assert!(matches!(err, SeedSetupError::NotUtf8 { ref file } if file == "01_a.sql"));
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
