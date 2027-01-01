//! On Windows, the first thread gets 8 MB of stack, as elsewhere: the calls of a game may take 1 MB alone (`native/src/machine.rs`).
//! On a Mac, SDL asks for the version of the system with a function of Apple's compiler, whose library Rust leaves out.

use std::{env, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let system = env::var("CARGO_CFG_TARGET_OS");
    if system.as_deref() == Ok("windows") {
        println!("cargo::rustc-link-arg-bins=-Wl,--stack,{}", 8 << 20);
    }
    if system.as_deref() != Ok("macos") {
        return;
    }
    let output = Command::new("clang").arg("--print-runtime-dir").output().expect("clang, from the tools of Apple");
    let folder = String::from_utf8_lossy(&output.stdout);
    // Only what is asked for is taken from it.
    println!("cargo::rustc-link-arg={}/libclang_rt.osx.a", folder.trim());
}
