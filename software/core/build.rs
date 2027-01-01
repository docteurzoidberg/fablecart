//! The memory of the core in a page stops at 256 MB, in pages of 64 KB for who reads the file: 4096. No game within its limits needs as much, states included
//! (measured on 2027-01-01: 20 MB at most for our games, 236 MB for one that takes everything it may). Without a maximum, a wrong file could fill
//! the computer of the player.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg-cdylib=--max-memory={}", 256 << 20);
    }
}
