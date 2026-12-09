// include_dir! and migrate! do not report the embedded files to cargo on stable.
fn main() {
    println!("cargo:rerun-if-changed=../seeds");
    println!("cargo:rerun-if-changed=../migrations");
}
