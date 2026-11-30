// include_dir! does not report the embedded seed files to cargo on stable.
fn main() {
    println!("cargo:rerun-if-changed=../seeds");
}
