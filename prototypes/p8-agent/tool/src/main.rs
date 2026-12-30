//! The one command of an agent that makes a game.
//!
//! Prototype: it drives the tools of the other prototypes, where they were built.

mod card;
mod player;
mod tests;

use serde_json::{Value, json};
use std::{fs, io::Write, path::{Path, PathBuf}, process::{Command, ExitCode}, time::SystemTime};

/// Beginning of the warning of a run whose game slows down.
const TOO_HEAVY: &str = "too heavy: ";

const HELP: &str = "\
console new DIR --language typescript|rust   creates a game that already runs, in a new folder
console build                                checks the game and makes dist/TITLE.wasm, the only file to publish
console run [options]                        checks, plays without a window, prints a JSON report
    --frames N         stops after N frames (600, ten seconds, when missing)
    --press LIST       buttons to hold, such as \"30 a; 60-120 right; 90-95 right+a\", and the mouse: \"20 mouse 46,37; 25 click\"
    --inputs FILE      the same, one rule per line, or a game recorded by play
    --shots LIST       pictures to keep, such as 60,120,200-260/20 (24 at most)
    --wav FILE         keeps the sound
    --save-at N --save FILE, --load FILE     keeps and restores a moment of the same cartridge
    --start-save FILE  what save() kept for the player in a previous game: nothing when missing
    --end-save FILE    writes what save() keeps at the end
console test [TITLE]                         runs the tests described in tests/TESTS.md, or those with these words in their
                                             title, and compares them with their expected results
console play [--port N] [--load]             checks, then serves the game to the player until stopped,
                                             and records what they play in out/played/N.inputs;
                                             --load shows under the picture how heavy the game is
console play FILE.wasm [--port N] [--load]   plays a cartridge made by someone else, from any folder; records nothing

The other commands, except new, work in the folder of a game. Buttons: left right up down
a b x y l r start select, and 2:left for player 2.";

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
        "frames": 0, "warnings": [], "log": [], "watched": {}, "shots": [], "sheet": null, "save": null, "sprites": { "most": 0, "frame": 0 },
        "sound": { "peak_percent": 0.0, "played": [] }, "load": null, "speed": { "average_ms": 0.0, "slowest_ms": 0.0, "slowest_frame": 0 },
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
        fs::write(folder.join(".gitignore"), "/dist/\n/out/\n/target/\n")?;
        fs::create_dir_all(folder.join("sdk/src"))?;
        if language == "typescript" {
            fs::remove_dir(folder.join("sdk/src"))?;
            fs::copy(places.typescript.join("sdk/cart-sdk.d.ts"), folder.join("sdk/cart-sdk.d.ts"))?;
        } else {
            fs::copy(places.p2.join("cart-sdk/src/lib.rs"), folder.join("sdk/src/lib.rs"))?;
            fs::copy(places.libraries.join("game-rust/src/voxel.rs"), folder.join("sdk/voxel.rs"))?;
        }
        let name = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        fs::write(folder.join(card::FILE), card::new(&name))?;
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

/// What the cartridge builder found suspicious.
fn warnings(output: &str) -> Vec<String> {
    output.lines().filter_map(|l| l.strip_prefix("warning: ")).map(str::to_owned).collect()
}

/// Paths are given from the folder of the project, not from the one of the game.
fn from_project(errors: &str) -> String {
    let named = |l: &str| [".ts:", ".txt:", ".png:"].iter().any(|end| l.split(' ').next().is_some_and(|place| place.contains(end)));
    errors.lines().map(|l| if named(l) { format!("game/{l}") } else { l.to_owned() }).collect::<Vec<_>>().join("\n")
}

/// Makes the cartridge of the trials: its errors name their line. Returns it with the warnings.
fn build() -> Result<(PathBuf, Vec<String>), Value> {
    let places = places();
    let out = PathBuf::from("out/game.wasm");
    if !["game/src/main.ts", "game/src/lib.rs"].iter().any(|f| Path::new(f).exists()) {
        return Err(failure("build", "no game here: expected game/src/main.ts or game/src/lib.rs"));
    }
    let mut notes: Vec<String> = card::complete().map_err(|e| failure("build", e))?.into_iter().collect();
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
        let output = command(&cart, &["pack", program, "-o", text(&out), "--libraries", libraries, "--files", "game"]);
        notes.extend(warnings(&output.map_err(|e| failure("build", from_project(&e)))?));
        Ok((out, notes))
    } else {
        let (runtime, sdk) = (places.typescript.join("build/runtime.wasm"), places.typescript.join("sdk"));
        let tsc = places.typescript.join("vendor/typescript/lib/tsc");
        let arguments =
            ["build", "game", "-o", text(&out), "--runtime", text(&runtime), "--sdk", text(&sdk), "--tsc", text(&tsc), "--libraries", libraries];
        let output = command(&cart, &arguments).map_err(|e| failure("build", from_project(&e)))?;
        notes.extend(warnings(&output));
        Ok((out, notes))
    }
}

/// When the last file of a folder changed.
fn last_change(folder: &Path) -> Option<SystemTime> {
    let entries = fs::read_dir(folder).ok()?.flatten();
    entries.filter_map(|entry| if entry.path().is_dir() { last_change(&entry.path()) } else { entry.metadata().ok()?.modified().ok() }).max()
}

/// What the last runs of this version of the game say about its speed: a game that slows down is published all the same.
fn slow_runs() -> Vec<String> {
    let changed = last_change(Path::new("game"));
    let tests = fs::read_dir("out/tests").into_iter().flatten().flatten().map(|folder| folder.path().join("reports/run.json"));
    let mut runs: Vec<PathBuf> = tests.chain([PathBuf::from("out/reports/run.json")]).collect();
    runs.retain(|run| run.metadata().and_then(|m| m.modified()).ok() > changed);
    runs.sort();
    let slow = |run: &PathBuf| {
        let report: Value = serde_json::from_str(&fs::read_to_string(run).ok()?).ok()?;
        let warning = report["warnings"].as_array()?.iter().filter_map(Value::as_str).find(|w| w.starts_with(TOO_HEAVY))?;
        Some(format!("{warning}, in {}. Players will see it on every computer: AGENTS.md says how to make a game lighter", text(run)))
    };
    runs.iter().filter_map(slow).collect()
}

/// Makes the file to publish, alone in its folder.
fn publish() -> Result<Value, Value> {
    let error = |e: String| failure("build", e);
    let (cart, mut notes) = build()?;
    let card = card::read().map_err(error)?;
    if card.debug {
        notes.push("debug=yes: the browser of the players will receive the messages of log(). Write debug=no in game/cart.txt before you publish".into());
    }
    notes.extend(slow_runs());
    let file = PathBuf::from(format!("dist/{}.wasm", card::file_name(&card.title)));
    fs::create_dir_all("dist").map_err(|e| error(e.to_string()))?;
    // The title may have changed.
    for old in fs::read_dir("dist").into_iter().flatten().flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "wasm")) {
        fs::remove_file(old).map_err(|e| error(e.to_string()))?;
    }
    let script = !Path::new("Cargo.toml").exists();
    let tools = places().typescript;
    let compiler = tools.join("build/compiler.wasm");
    let mut arguments = vec!["publish", text(&cart), "-o", text(&file)];
    if script && !card.open_source {
        arguments.extend(["--compiler", text(&compiler)]);
    }
    command(&tools.join("cli/target/release/cart"), &arguments).map_err(error)?;
    let note = if card.cover.is_empty() { "no cover: when the game is finished, offer to make game/cover.png for its page" } else { "" };
    let source = if script && card.open_source { "readable by anyone in the published file" } else { "not in the published file" };
    Ok(json!({ "ok": true, "publish": file, "bytes": fs::metadata(&file).map_or(0, |m| m.len()), "source": source, "warnings": notes, "note": note }))
}

/// Options of `run`, for the console without a window.
fn run_arguments(options: &[String]) -> Result<Vec<String>, Value> {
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
            "--frames" | "--inputs" | "--shots" | "--wav" | "--save-at" | "--save" | "--load" | "--start-save" | "--end-save" => arguments.extend([option.clone(), value.clone()]),
            _ => return Err(error(format!("unknown option {option}\n{HELP}"))),
        }
    }
    Ok(arguments)
}

fn run(options: &[String]) -> Result<Value, Value> {
    let arguments = run_arguments(options)?;
    let (cart, found) = build()?;
    play_alone(&cart, found, &arguments, Path::new("out"))
}

/// Plays without a window and without a player. `found` is what the build has to say, `out` receives the pictures and the reports.
fn play_alone(cart: &Path, found: Vec<String>, arguments: &[String], out: &Path) -> Result<Value, Value> {
    let error = |e: String| failure("run", e);
    // Pictures of the previous run would be misleading.
    let (shots, reports) = (out.join("shots"), out.join("reports"));
    for folder in [&shots, &reports] {
        let _ = fs::remove_dir_all(folder);
        fs::create_dir_all(folder).map_err(|e| error(e.to_string()))?;
    }
    let [run, sound, log] = ["run.json", "sound.txt", "log.txt"].map(|file| reports.join(file));
    let mut all = vec![text(cart), "--shots-dir", text(&shots), "--json", text(&run), "--sound-report", text(&sound), "--log", text(&log)];
    all.extend(arguments.iter().map(String::as_str));
    let result = command(&places().p2.join("target/release/headless"), &all);
    // Without a report, the run did not even start.
    let mut report = fs::read_to_string(&run).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    if let Some(list) = report.as_mut().and_then(|r| r["warnings"].as_array_mut()) {
        list.splice(0..0, found.into_iter().map(Value::from));
    }
    // The script engine only knows the folder of the game.
    if let Some(Value::String(message)) = report.as_mut().and_then(|r| r.get_mut("error")) {
        *message = message.replace("(src/", "(game/src/");
    }
    match report {
        Some(report) if report["ok"] == true => Ok(report),
        Some(report) => Err(report),
        None => Err(failure("run", result.err().unwrap_or_default().trim_start_matches("error: "))),
    }
}

/// Runs the tests that the agent described, in the order of their file: one may need the save of another.
fn test(words: &[String]) -> Result<Value, Value> {
    let error = |e: String| failure("test", e);
    let file = fs::read_to_string(tests::FILE).map_err(|_| error(format!("no {}: tests are optional, AGENTS.md says how to describe them", tests::FILE)))?;
    let wanted = words.join(" ").to_lowercase();
    // Each test has its own folder, whose number is its place in the file.
    let mut chosen: Vec<_> = tests::parse(&file).map_err(error)?.into_iter().enumerate().collect();
    chosen.retain(|(_, t)| t.title.to_lowercase().contains(&wanted));
    if chosen.is_empty() {
        return Err(error(format!("no test has \"{wanted}\" in its title")));
    }
    let (cart, found) = build()?;
    // Pictures of a test that has changed its name would be misleading.
    let _ = fs::remove_dir_all("out/tests");
    let (mut results, mut without_run, mut failed) = (Vec::new(), Vec::new(), 0);
    for (place, test) in chosen {
        let Some(options) = &test.options else {
            without_run.push(json!({ "test": test.title, "checks": test.checks }));
            continue;
        };
        let out = PathBuf::from(format!("out/tests/{:02}-{}", place + 1, card::file_name(&test.title)));
        let answer = run_arguments(options).and_then(|arguments| play_alone(&cart, vec![], &arguments, &out));
        let failures: Vec<String> = match &answer {
            Ok(report) => test.expected.iter().filter_map(|e| e.problem(report)).collect(),
            Err(report) => vec![report["error"].as_str().unwrap_or("the game stopped").to_owned()],
        };
        failed += usize::from(!failures.is_empty());
        let (Ok(report) | Err(report)) = &answer;
        let warnings = report["warnings"].as_array().cloned().unwrap_or_default();
        results.push(json!({ "test": test.title, "ok": failures.is_empty(), "failures": failures, "warnings": warnings, "look": test.look, "sheet": report["sheet"], "folder": out }));
    }
    let answer = json!({ "ok": failed == 0, "passed": results.len() - failed, "failed": failed, "warnings": found, "tests": results, "without_run": without_run });
    if failed == 0 { Ok(answer) } else { Err(answer) }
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
        Some("build") => publish(),
        Some("run") => run(rest).map_err(|answer| if answer["frames"].is_null() { empty_report(answer) } else { answer }),
        Some("test") => test(rest),
        Some("play") => {
            // A cartridge of someone else is played as it is. Without one, it is the game of this folder.
            let given = rest.first().filter(|a| !a.starts_with("--")).map(PathBuf::from);
            let record = given.is_none();
            let cart = given.map_or_else(|| build().map(|(cart, _)| cart), |file| player::cartridge(&file).map(|()| file).map_err(|e| failure("play", e)));
            cart.and_then(|cart| player::serve(&cart, &places().p2, option("--port"), rest.iter().any(|a| a == "--load"), record).map_err(|e| failure("play", e)))
        }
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
