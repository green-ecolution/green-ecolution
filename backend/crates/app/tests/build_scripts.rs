use std::{fs, path::Path};

/// `include_dir!` and `migrate!` do not report the embedded files to cargo on stable, so
/// without `rerun-if-changed` an edited seed or a new migration leaves the build stale.
#[test]
fn every_embedded_directory_reruns_the_build_script_of_its_crate() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut expected = vec![
        ("server/build.rs".to_owned(), "seeds".to_owned()),
        ("server/build.rs".to_owned(), "../../migrations".to_owned()),
        ("app/build.rs".to_owned(), "legacy_migrations".to_owned()),
        (
            "testkit/build.rs".to_owned(),
            "test_module/migrations".to_owned(),
        ),
    ];
    for module in fs::read_dir(crates.join("modules")).unwrap() {
        let name = module.unwrap().file_name().to_string_lossy().into_owned();
        for dir in ["seeds", "migrations"] {
            if crates.join("modules").join(&name).join(dir).is_dir() {
                expected.push((
                    format!("modules/{name}/server/build.rs"),
                    format!("../{dir}"),
                ));
            }
        }
    }

    let missing: Vec<String> = expected
        .into_iter()
        .filter(|(script, dir)| {
            fs::read_to_string(crates.join(script)).map_or(true, |source| {
                !source.contains(&format!("cargo:rerun-if-changed={dir}\""))
            })
        })
        .map(|(script, dir)| format!("{script} lacks rerun-if-changed={dir}"))
        .collect();
    assert!(missing.is_empty(), "{missing:#?}");
}
