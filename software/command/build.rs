//! The first thread of a program has 1 MB of stack on Windows, and 8 elsewhere. The calls of a game may take 1 MB alone (`native/src/machine.rs`).

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo::rustc-link-arg-bins=-Wl,--stack,{}", 8 << 20);
    }
}
