use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

pub fn backend_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `cargo metadata` of the backend workspace with `extra` arguments.
pub fn cargo_metadata(extra: &[&str]) -> Value {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| env!("CARGO").to_owned()))
        .args(["metadata", "--format-version", "1", "--locked"])
        .args(extra)
        .arg("--manifest-path")
        .arg(backend_root().join("Cargo.toml"))
        .output()
        .expect("cargo metadata runs");
    assert!(
        output.status.success(),
        "cargo metadata failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON")
}

pub fn is_harness(package: &Value) -> bool {
    package["metadata"]["geco"]["role"] == "harness"
}
