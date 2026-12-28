//! The one command of an agent that makes a game.
//!
//! Prototype: it drives the tools of the other prototypes, where they were built.

mod player;

use serde_json::{Value, json};
use std::{fs, io::Write, path::{Path, PathBuf}, process::{Command, ExitCode}};

const HELP: &str = "\
console new DIR --language typescript|rust   creates a game that already runs
console build                                checks the game and makes out/game.wasm
console run [options]                        builds, plays without a window, prints a JSON report
    --frames N         stops after N frames (600, ten seconds, when missing)
    --press LIST       buttons to hold, such as \"30 a; 60-120 right; 90-95 right+a\"
    --inputs FILE      the same, one rule per line, or a game recorded by play
    --shots LIST       pictures to keep, such as 60,120,200-260/20 (24 at most)
    --wav FILE         keeps the sound
    --save-at N --save FILE, --load FILE     keeps and restores a moment of the same cartridge
console play [--port N]                      builds, then serves the game to the player until stopped,
                                             and records what they play in out/played/N.inputs

Every command except new works in the folder of a game. Buttons: left right up down a b start select.";

struct Places {
    typescript: PathBuf,
    p2: PathBuf,
    libraries: PathBuf,
    templates: PathBuf,
}

fn places() -> Places {
    let prototypes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("the prototypes are there");
    Places {
        typescript: prototypes.join("p3-typescript"),
        p2: prototypes.join("p2-abi"),
        libraries: prototypes.join("p6-voxel"),
        templates: prototypes.join("p8-agent/templates"),
    }
}

/// What went wrong, for the JSON answer.
fn failure(step: &str, message: impl std::fmt::Display) -> Value {
    json!({ "ok": false, "step": step, "error": message.to_string().trim_end() })
}

/// A run that did not start still answers with every key of a report.
fn empty_report(mut failure: Value) -> Value {
    let rest = json!({
        "frames": 0, "warnings": [], "log": [], "watched": {}, "shots": [], "sheet": null, "sprites": { "most": 0, "frame": 0 },
        "sound": { "peak_percent": 0.0, "played": [] }, "speed": { "average_ms": 0.0, "slowest_ms": 0.0, "slowest_frame": 0 },
    });
    if let (Some(answer), Value::Object(rest)) = (failure.as_object_mut(), rest) {
        answer.extend(rest);
    }
    failure
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() { copy_tree(&entry.path(), &target)? } else { fs::copy(entry.path(), target).map(|_| ())? }
    }
    Ok(())
}

fn new(folder: &Path, language: &str) -> Result<Value, Value> {
    if !["typescript", "rust"].contains(&language) {
        return Err(failure("new", "choose --language typescript or --language rust"));
    }
    if folder.read_dir().is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(failure("new", format!("{} is not empty", folder.display())));
    }
    let places = places();
    let create = || -> std::io::Result<()> {
        let common = places.templates.join("common");
        let own = places.templates.join(language);
        copy_tree(&own.join("files"), folder)?;
        let guide = fs::read_to_string(common.join("AGENTS.md"))?;
        fs::write(folder.join("AGENTS.md"), guide.replace("{{LANGUAGE}}\n", &fs::read_to_string(own.join("guide.md"))?))?;
        // Claude Code reads this name.
        fs::write(folder.join("CLAUDE.md"), "@AGENTS.md\n")?;
        fs::write(folder.join(".gitignore"), "/out/\n/target/\n")?;
        fs::create_dir_all(folder.join("sdk/src"))?;
        if language == "typescript" {
            fs::remove_dir(folder.join("sdk/src"))?;
            fs::copy(places.typescript.join("sdk/cart-sdk.d.ts"), folder.join("sdk/cart-sdk.d.ts"))?;
        } else {
            fs::copy(places.p2.join("cart-sdk/src/lib.rs"), folder.join("sdk/src/lib.rs"))?;
            fs::copy(places.libraries.join("game-rust/src/voxel.rs"), folder.join("sdk/voxel.rs"))?;
        }
        fs::copy(places.libraries.join("library/voxel.d.ts"), folder.join("sdk/voxel.d.ts"))?;
        let launcher = folder.join("console");
        fs::write(&launcher, format!("#!/bin/sh\ncd \"$(dirname \"$0\")\" && exec \"{}\" \"$@\"\n", std::env::current_exe()?.display()))?;
        #[cfg(unix)]
        fs::set_permissions(&launcher, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
        Ok(())
    };
    create().map_err(|e| failure("new", e))?;
    Ok(json!({ "ok": true, "folder": folder, "next": "read AGENTS.md in this folder, then use ./console" }))
}

fn command(program: &Path, arguments: &[&str]) -> Result<String, String> {
    run_command(program, Command::new(program).args(arguments))
}

fn run_command(program: &Path, command: &mut Command) -> Result<String, String> {
    let output = command.output().map_err(|e| format!("cannot run {}: {e}", program.display()))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
    if output.status.success() { Ok(text) } else { Err(text) }
}

/// Compiler flags that keep the folders of the player out of the game they may share.
fn anonymous_paths() -> String {
    let home = std::env::var("CARGO_HOME").or_else(|_| std::env::var("HOME").map(|h| h + "/.cargo")).unwrap_or_default();
    let sysroot = command(Path::new("rustc"), &["--print", "sysroot"]).unwrap_or_default();
    let here = std::env::current_dir().unwrap_or_default();
    [(home.as_str(), "cargo"), (sysroot.trim(), "rust"), (text(&here), "game")]
        .iter()
        .filter(|(folder, _)| !folder.is_empty())
        .map(|(folder, name)| format!("--remap-path-prefix={folder}={name}"))
        .collect::<Vec<_>>()
        // This separator allows spaces in the folders.
        .join("\u{1f}")
}

fn text(path: &Path) -> &str {
    path.to_str().expect("paths are readable text")
}

fn build() -> Result<PathBuf, Value> {
    let places = places();
    let out = PathBuf::from("out/game.wasm");
    fs::create_dir_all("out").map_err(|e| failure("build", e))?;
    let cart = places.typescript.join("cli/target/release/cart");
    let libraries = places.libraries.join("build/libraries");
    let libraries = text(&libraries);
    if Path::new("Cargo.toml").exists() {
        let error = |text: String| {
            // Only what the author can act on.
            let useful = text.lines().filter(|l| !l.trim_start().starts_with("Compiling") && !l.contains("could not compile"));
            failure("build", useful.collect::<Vec<_>>().join("\n"))
        };
        let arguments = ["build", "--release", "--quiet", "--target", "wasm32-unknown-unknown", "--message-format", "short"];
        let cargo = Path::new("cargo");
        run_command(cargo, Command::new(cargo).args(arguments).env("CARGO_ENCODED_RUSTFLAGS", anonymous_paths())).map_err(error)?;
        let program = "target/wasm32-unknown-unknown/release/game.wasm";
        command(&cart, &["pack", program, "-o", text(&out), "--libraries", libraries]).map_err(|e| failure("build", e))?;
    } else if Path::new("game/main.ts").exists() {
        let (runtime, sdk) = (places.typescript.join("build/runtime.wasm"), places.typescript.join("sdk"));
        let tsc = places.typescript.join("vendor/typescript/lib/tsc");
        let arguments =
            ["build", "game", "-o", text(&out), "--runtime", text(&runtime), "--sdk", text(&sdk), "--tsc", text(&tsc), "--libraries", libraries];
        // Paths are given from the folder of the project.
        command(&cart, &arguments).map_err(|e| {
            let in_game = |l: &str| if l.starts_with(' ') || !l.contains(".ts:") { l.to_owned() } else { format!("game/{l}") };
            failure("build", e.lines().map(in_game).collect::<Vec<_>>().join("\n"))
        })?;
    } else {
        return Err(failure("build", "no game here: expected game/main.ts or Cargo.toml"));
    }
    Ok(out)
}

fn run(options: &[String]) -> Result<Value, Value> {
    let error = |e: String| failure("run", e);
    let mut arguments: Vec<String> = Vec::new();
    let mut list = options.iter();
    while let Some(option) = list.next() {
        let value = list.next().ok_or_else(|| error(format!("{option} needs a value")))?;
        match option.as_str() {
            "--press" => {
                fs::create_dir_all("out").map_err(|e| error(e.to_string()))?;
                fs::write("out/press.inputs", value.replace(';', "\n")).map_err(|e| error(e.to_string()))?;
                arguments.extend(["--inputs".into(), "out/press.inputs".into()]);
            }
            "--frames" | "--inputs" | "--shots" | "--wav" | "--save-at" | "--save" | "--load" => arguments.extend([option.clone(), value.clone()]),
            _ => return Err(error(format!("unknown option {option}\n{HELP}"))),
        }
    }
    let cart = build()?;
    // Pictures of the previous run would be misleading.
    let _ = fs::remove_dir_all("out/shots");
    let _ = fs::remove_file("out/run.json");
    let _ = fs::remove_file("out/log.txt");
    fs::create_dir_all("out/shots").map_err(|e| error(e.to_string()))?;
    let mut all = vec![text(&cart), "--shots-dir", "out/shots", "--json", "out/run.json", "--sound-report", "out/sound.txt", "--log", "out/log.txt"];
    all.extend(arguments.iter().map(String::as_str));
    let result = command(&places().p2.join("target/release/headless"), &all);
    // Without a report, the run did not even start.
    let report = fs::read_to_string("out/run.json").ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    match report {
        Some(report) if report["ok"] == true => Ok(report),
        Some(report) => Err(report),
        None => Err(failure("run", result.err().unwrap_or_default().trim_start_matches("error: "))),
    }
}

/// Prints without a panic when the reader stops listening, as `| head` does.
fn say(text: impl std::fmt::Display) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.is_empty() || arguments.iter().any(|a| a == "--help" || a == "-h") {
        say(HELP);
        return ExitCode::SUCCESS;
    }
    let rest = arguments.get(1..).unwrap_or_default();
    let option = |name: &str| rest.iter().position(|a| a == name).and_then(|i| rest.get(i + 1)).map(String::as_str);
    let result = match arguments.first().map(String::as_str) {
        Some("new") if !rest.is_empty() => new(Path::new(&rest[0]), option("--language").unwrap_or_default()),
        Some("build") => build().map(|cart| json!({ "ok": true, "cartridge": cart, "bytes": fs::metadata(&cart).map_or(0, |m| m.len()) })),
        Some("run") => run(rest).map_err(|answer| if answer["frames"].is_null() { empty_report(answer) } else { answer }),
        Some("play") => build().and_then(|cart| player::serve(&cart, &places().p2, option("--port")).map_err(|e| failure("play", e))),
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    };
    let (answer, code) = match result {
        Ok(answer) => (answer, ExitCode::SUCCESS),
        Err(answer) => (answer, ExitCode::FAILURE),
    };
    say(format_args!("{answer:#}"));
    code
}
