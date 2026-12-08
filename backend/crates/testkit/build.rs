// migrate! does not report the embedded files to cargo on stable.
fn main() {
    println!("cargo:rerun-if-changed=test_module/migrations");
    println!("cargo:rerun-if-changed=stock_module/migrations");
    println!("cargo:rerun-if-changed=chore_module/migrations");
}
