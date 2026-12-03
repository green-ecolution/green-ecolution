use std::collections::BTreeMap;

use include_dir::Dir;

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

#[cfg(test)]
mod tests {
    use super::*;
    use include_dir::{DirEntry, File};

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
}
