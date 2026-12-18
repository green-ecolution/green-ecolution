// migrate! does not report the embedded files to cargo on stable.
fn main() {
    println!("cargo:rerun-if-changed=legacy_migrations");
}
