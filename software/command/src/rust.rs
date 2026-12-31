//! What a game in Rust needs on this computer. TypeScript needs nothing.

use std::process::Command;

const TARGET: &str = "wasm32-unknown-unknown";

fn answers(program: &str, arguments: &[&str]) -> Option<String> {
    let output = Command::new(program).args(arguments).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// What is missing to compile, and what to do about it. The agent reads it: installing is the choice of the player.
pub fn missing() -> Option<String> {
    if answers("cargo", &["--version"]).is_none() || answers("rustc", &["--version"]).is_none() {
        return Some(format!(
            "Rust is not installed on this computer, or this terminal does not see it yet: open a new one if it was just installed. Ask the player before installing anything: \
             Rust comes from https://rustup.rs, then `rustup target add {TARGET}`. A game in TypeScript needs nothing"
        ));
    }
    let libraries = answers("rustc", &["--print", "target-libdir", "--target", TARGET])?;
    if std::path::Path::new(&libraries).is_dir() {
        return None;
    }
    Some(if answers("rustup", &["--version"]).is_some() {
        format!("Rust cannot compile for the console yet. Ask the player, then run `rustup target add {TARGET}`")
    } else {
        format!("this Rust cannot compile for the console: its target {TARGET} is missing, and rustup, which adds it, is not installed. Add this target with the program that installed Rust, or install Rust from https://rustup.rs. Ask the player first")
    })
}
