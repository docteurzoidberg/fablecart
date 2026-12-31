//! On a Mac, SDL asks for the version of the system with a function of Apple's compiler, whose library Rust leaves out.

use std::{env, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let output = Command::new("clang").arg("--print-runtime-dir").output().expect("clang, from the tools of Apple");
    let folder = String::from_utf8_lossy(&output.stdout);
    // Only what is asked for is taken from it.
    println!("cargo::rustc-link-arg={}/libclang_rt.osx.a", folder.trim());
}
