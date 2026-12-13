// Rebuild when entries change, so the embedded database is never stale.
fn main() {
    println!("cargo:rerun-if-changed=pages");
}
