//! The one command of an agent that makes a game. It plays without a window by itself, and drives the tools that make cartridges.

mod alone;
mod card;
mod install;
mod places;
mod player;
mod run_report;
mod rust;
mod site;
mod sound_report;
mod tests;
mod version;

use native::machine::Machine;
use places::Places;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::{Path, PathBuf}, process::{Command, ExitCode}};

/// Beginning of the warning of a run whose game slows down.
const TOO_HEAVY: &str = "too heavy: ";

/// Beside each report: the fingerprint of the cartridge that was played.
const PLAYED_CART: &str = "played.sha256";

/// Bytes of a cartridge, once published.
const MAX_CARTRIDGE: u64 = 8 << 20;

const HELP: &str = "\
fablecart new DIR --language typescript|rust    creates a game that already runs, in a new folder
fablecart build                                 checks the game and makes dist/TITLE.wasm, the only file to publish
fablecart run [options]                         checks, plays without a window, prints a JSON report
    --frames N         stops after N frames (600, ten seconds, when missing)
    --press LIST       buttons to hold, such as \"30 a; 60-120 right; 90-95 right+a\", and the mouse: \"20 mouse 46,37; 25 click\"
    --inputs FILE      the same, one rule per line, or a game recorded by play
    --shots LIST       pictures to keep, such as 60,120,200-260/20 (24 at most)
    --wav FILE         keeps the sound
    --save-at N --save FILE, --load FILE     keeps and restores a moment of the same cartridge
    --start-save FILE  what save() kept for the player in a previous game: nothing when missing
    --end-save FILE    writes what save() keeps at the end
    --language en      the language of the player, one of those of game/cart.txt; the first of them when missing
fablecart run FILE.wasm [options]               plays a cartridge as it is, from any folder, without a report on the
                                                screen: made for the tests of the console
fablecart test [TITLE]                          runs the tests described in tests/TESTS.md, or those with these words in their
                                                title, and compares them with their expected results
fablecart play [--browser]                      checks, then opens the game in a window until the player closes it,
                                                and records what they play in out/played/N.inputs
fablecart play FILE.wasm [--browser]            plays a cartridge made by someone else, from any folder; records nothing
                                                in a folder without a game: the menu of the console, with the games of the
                                                repository of the player, or of this folder
    --browser          in a page of the browser, served until stopped. Always so where the console has no window yet
    --site ADDRESS     the menu shows the games of this site, and not those of the usual one
    --port N           the page at this address
    --load             the page, with how heavy the game is under the picture
fablecart --version                             tells the version of the console

fablecart setup [--command] [--path]            from its decompressed archive, installs the console for you alone, in your own folder;
                                                --command lets you type fablecart in your terminals: a link in ~/.local/bin, and --path adds
                                                that folder to the PATH of your shell. On Windows, --command alone changes the PATH.
                                                --no-command removes both
fablecart update [VERSION|FILE.tar.gz]          downloads and installs the latest version, keeps the others, and tries the games
                                                of this folder again, or those in its folder games
fablecart use VERSION                           goes back to an installed version, or forward again
fablecart uninstall [VERSION...] [--all [--data]]   lists the installed versions, or removes some, or all of them;
                                                --data also removes what the games kept for you
fablecart login [--site ADDRESS]                keeps the key of your account on the site, which you type yourself; logout forgets it
fablecart publish [--agreed ADDRESS]            tests the game and plays its cartridge, then sends it to the site. A new game is only sent
                                                once the player has agreed to the address that the first answer tells
fablecart renew                                 gives a game the functions of this version, and tries it again

new, setup, update, use, uninstall, login and logout work from any folder, the others in the folder of a game. Buttons: left right up down
a b x y l r start select, and 2:left for player 2.";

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

pub(crate) fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() { copy_tree(&entry.path(), &target)? } else { fs::copy(entry.path(), target).map(|_| ())? }
    }
    Ok(())
}

/// The guide of a game for its agent.
fn guide(places: &Places, language: &str) -> std::io::Result<String> {
    let guide = fs::read_to_string(places.templates.join("common/AGENTS.md"))?;
    let own = fs::read_to_string(places.templates.join(language).join("guide.md"))?;
    Ok(guide.replace("{{LANGUAGE}}\n", &own).replace("{{FABLECART}}", &places::typed()))
}

/// The functions of the console, in the folder of a game.
fn copy_sdk(places: &Places, language: &str, folder: &Path) -> std::io::Result<()> {
    let sdk = folder.join("sdk");
    if language == "typescript" {
        fs::create_dir_all(&sdk)?;
        fs::copy(places.sdk.join("cart-sdk.d.ts"), sdk.join("cart-sdk.d.ts"))?;
    } else {
        fs::create_dir_all(sdk.join("src"))?;
        fs::copy(&places.rust_sdk, sdk.join("src/lib.rs"))?;
        fs::copy(&places.rust_voxel, sdk.join("voxel.rs"))?;
    }
    fs::copy(places.libraries.join("voxel.d.ts"), sdk.join("voxel.d.ts"))?;
    copy_sheets(&places.sheets, &sdk.join("docs"))
}

/// The reference sheets, without what only serves the repository of the console: its index, the other language, and the places of its code.
fn copy_sheets(from: &Path, to: &Path) -> std::io::Result<()> {
    // A sheet of another version must not stay beside those of this one.
    if to.exists() {
        fs::remove_dir_all(to)?;
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") && !name.ends_with(".fr.md") && name != "README.md" {
            let text = fs::read_to_string(from.join(&name))?;
            fs::write(to.join(&name), sheet_for_a_game(&text))?;
        }
    }
    Ok(())
}

fn sheet_for_a_game(text: &str) -> String {
    let ours = |paragraph: &&str| !paragraph.starts_with("**English**") && !paragraph.starts_with("Code: ");
    text.split("\n\n").filter(ours).collect::<Vec<_>>().join("\n\n")
}

/// After a change of version: gives the game the functions of this one, and tries it again.
fn renew() -> Result<Value, Value> {
    let error = |e: std::io::Error| failure("renew", e);
    let places = Places::find().map_err(|e| failure("renew", e))?;
    if !Path::new(card::FILE).exists() {
        return Err(failure("renew", "no game here: go to the folder of the game first"));
    }
    let language = if Path::new("Cargo.toml").exists() { "rust" } else { "typescript" };
    copy_sdk(&places, language, Path::new(".")).map_err(error)?;
    let guide = guide(&places, language).map_err(error)?;
    let mut answer = if Path::new(tests::FILE).exists() { test(&[])? } else { build().map(|(_, warnings)| json!({ "ok": true, "warnings": warnings }))? };
    // The author may have written in theirs.
    if fs::read_to_string("AGENTS.md").is_ok_and(|own| own != guide) {
        fs::create_dir_all("out").and_then(|()| fs::write("out/AGENTS.md", guide)).map_err(error)?;
        answer["guide"] = json!("AGENTS.md is not the guide of this version, which is in out/AGENTS.md: replace it, and keep what was added for this game");
    }
    Ok(answer)
}

fn new(folder: &Path, language: &str) -> Result<Value, Value> {
    if !["typescript", "rust"].contains(&language) {
        return Err(failure("new", "choose --language typescript or --language rust"));
    }
    if folder.read_dir().is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(failure("new", format!("{} is not empty", folder.display())));
    }
    let places = Places::find().map_err(|e| failure("new", e))?;
    let create = || -> std::io::Result<()> {
        copy_tree(&places.templates.join(language).join("files"), folder)?;
        fs::write(folder.join("AGENTS.md"), guide(&places, language)?)?;
        // Claude Code reads this name.
        fs::write(folder.join("CLAUDE.md"), "@AGENTS.md\n")?;
        fs::write(folder.join(".gitignore"), "/dist/\n/out/\n/target/\n")?;
        copy_sdk(&places, language, folder)?;
        let name = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        fs::write(folder.join(card::FILE), card::new(&name))
    };
    create().map_err(|e| failure("new", e))?;
    let mut answer = json!({ "ok": true, "folder": folder, "next": "read AGENTS.md in this folder: it gives the commands" });
    if let Some(missing) = (language == "rust").then(rust::missing).flatten() {
        answer["warnings"] = json!([missing]);
    }
    Ok(answer)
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
    let home = std::env::var("CARGO_HOME").unwrap_or_else(|_| std::env::home_dir().map(|h| h.join(".cargo").display().to_string()).unwrap_or_default());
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

fn has_game() -> bool {
    ["game/src/main.ts", "game/src/lib.rs"].iter().any(|f| Path::new(f).exists())
}

/// Makes the cartridge of the trials: its errors name their line. Returns it with the warnings.
fn build() -> Result<(PathBuf, Vec<String>), Value> {
    let places = Places::find().map_err(|e| failure("build", e))?;
    let out = PathBuf::from("out/game.wasm");
    if !has_game() {
        return Err(failure("build", "no game here: go to the folder of the game first, the one that has game/src/main.ts or game/src/lib.rs"));
    }
    let mut notes: Vec<String> = card::complete().map_err(|e| failure("build", e))?.into_iter().collect();
    fs::create_dir_all("out").map_err(|e| failure("build", e))?;
    let libraries = text(&places.libraries);
    if Path::new("Cargo.toml").exists() {
        let error = |text: String| {
            // Only what the author can act on.
            let useful = text.lines().filter(|l| !l.trim_start().starts_with("Compiling") && !l.contains("could not compile"));
            failure("build", useful.collect::<Vec<_>>().join("\n"))
        };
        let arguments = ["build", "--release", "--quiet", "--target", "wasm32-unknown-unknown", "--message-format", "short"];
        let cargo = Path::new("cargo");
        run_command(cargo, Command::new(cargo).args(arguments).env("CARGO_ENCODED_RUSTFLAGS", anonymous_paths())).map_err(|e| rust::missing().map_or_else(|| error(e), |missing| failure("build", missing)))?;
        let program = "target/wasm32-unknown-unknown/release/game.wasm";
        let output = command(&places.cart, &["pack", program, "-o", text(&out), "--libraries", libraries, "--files", "game", "--console", version::OWN]);
        notes.extend(warnings(&output.map_err(|e| failure("build", from_project(&e)))?));
        Ok((out, notes))
    } else {
        let [runtime, sdk, tsc] = [&places.runtime, &places.sdk, &places.tsc].map(|p| text(p));
        let arguments = ["build", "game", "-o", text(&out), "--runtime", runtime, "--sdk", sdk, "--tsc", tsc, "--libraries", libraries, "--console", version::OWN];
        let output = command(&places.cart, &arguments).map_err(|e| failure("build", from_project(&e)))?;
        notes.extend(warnings(&output));
        Ok((out, notes))
    }
}

/// Tells two versions of a game apart. The dates of the files would not: the clock of a virtual computer can go back.
fn fingerprint(cart: &Path) -> Option<String> {
    Some(Sha256::digest(fs::read(cart).ok()?).iter().map(|byte| format!("{byte:02x}")).collect())
}

/// What the last runs of this version of the game say about its speed: a game that slows down is published all the same.
fn slow_runs(cart: &Path) -> Vec<String> {
    let Some(version) = fingerprint(cart) else { return Vec::new() };
    let tests = fs::read_dir("out/tests").into_iter().flatten().flatten().map(|folder| folder.path().join("reports/run.json"));
    let mut runs: Vec<PathBuf> = tests.chain([PathBuf::from("out/reports/run.json")]).collect();
    runs.retain(|run| fs::read_to_string(run.with_file_name(PLAYED_CART)).is_ok_and(|played| played == version));
    runs.sort();
    let slow = |run: &PathBuf| {
        let report: Value = serde_json::from_str(&fs::read_to_string(run).ok()?).ok()?;
        let warning = report["warnings"].as_array()?.iter().filter_map(Value::as_str).find(|w| w.starts_with(TOO_HEAVY))?;
        Some(format!("{warning}, in {}. Players will see it on every computer: AGENTS.md says how to make a game lighter", places::slashes(run)))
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
    notes.extend(slow_runs(&cart));
    let file = PathBuf::from(format!("dist/{}.wasm", card::file_name(&card.title)));
    fs::create_dir_all("dist").map_err(|e| error(e.to_string()))?;
    // The title may have changed.
    for old in fs::read_dir("dist").into_iter().flatten().flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "wasm")) {
        fs::remove_file(old).map_err(|e| error(e.to_string()))?;
    }
    let script = !Path::new("Cargo.toml").exists();
    let places = Places::find().map_err(error)?;
    let mut arguments = vec!["publish", text(&cart), "-o", text(&file)];
    if script && !card.open_source {
        arguments.extend(["--compiler", text(&places.compiler)]);
    }
    command(&places.cart, &arguments).map_err(error)?;
    let bytes = fs::metadata(&file).map_or(0, |m| m.len());
    if bytes > MAX_CARTRIDGE {
        // Nothing that cannot be published is left where the file to publish is.
        fs::remove_file(&file).map_err(|e| error(e.to_string()))?;
        return Err(error(format!("the cartridge has {bytes} bytes, {MAX_CARTRIDGE} at most: use smaller or fewer pictures and samples, or draw and compute them in the game")));
    }
    let missing = [
        (card.descriptions.is_empty(), "no description: write one short sentence in game/cart.txt, that says what the player does, such as description.fr=... for French, in the language of the player first"),
        (card.descriptions.iter().any(|(language, _)| language.is_empty()), "the description does not say its language: write description.fr= for French, description.en= for English"),
        (card.cover.is_empty(), "no cover: when the game is finished, offer to make game/cover.png for its page"),
    ];
    let note = missing.iter().filter(|(missing, _)| *missing).map(|(_, text)| *text).collect::<Vec<_>>().join("; ");
    let source = if script && card.open_source { "readable by anyone in the published file" } else { "not in the published file" };
    Ok(json!({ "ok": true, "publish": file, "bytes": bytes, "source": source, "warnings": notes, "note": note }))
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
            "--frames" | "--inputs" | "--shots" | "--wav" | "--save-at" | "--save" | "--load" | "--start-save" | "--end-save" | "--language" => arguments.extend([option.clone(), value.clone()]),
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
    let own = [text(cart), "--shots-dir", text(&shots), "--json", text(&run), "--sound-report", text(&sound), "--log", text(&log)].map(String::from);
    let options = alone::parse(&[&own, arguments].concat()).map_err(error)?;
    if let Some(version) = fingerprint(cart) {
        fs::write(reports.join(PLAYED_CART), version).map_err(|e| error(e.to_string()))?;
    }
    // A mistake of the console itself must still give an answer.
    let played = std::panic::catch_unwind(|| alone::run(&options, &mut Vec::new()).map_err(|e| e.to_string()));
    let result = played.unwrap_or_else(|_| Err("the console itself failed: this is not a mistake of the game".into()));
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
        None => Err(failure("run", result.err().unwrap_or_default())),
    }
}

/// Plays a cartridge as it is. What happened goes to the error output, for the tests of the console.
fn run_file(arguments: &[String]) -> Result<(), String> {
    let mut notes = Vec::new();
    let result = alone::parse(arguments).and_then(|options| alone::run(&options, &mut notes).map_err(|e| e.to_string()));
    let advice = || other_version(Path::new(arguments.first()?));
    let result = result.map_err(|error| advice().map_or(error.clone(), |advice| format!("{error}\n{advice}")));
    let _ = std::io::stderr().write_all(notes.iter().map(|note| format!("{note}\n")).collect::<String>().as_bytes());
    result
}

/// What to say when a cartridge made by another version does not play.
fn other_version(file: &Path) -> Option<String> {
    let made = version::made_with(&fs::read(file).ok()?)?;
    let advice = version::advice(&made)?;
    let installed = install::Home::find().ok().and_then(|home| home.other_player(&made, &file.display().to_string()));
    Some(installed.map_or(advice.clone(), |installed| format!("{advice}. {installed}")))
}

/// A cartridge of another version is tried first: the page could only say that it does not start.
fn check_version(file: &Path) -> Result<(), String> {
    let Some(advice) = other_version(file) else { return Ok(()) };
    let cart = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    Machine::new(&cart, true).map(|_| ()).map_err(|error| format!("{error}\n{advice}"))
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
    if arguments[0] == "--version" {
        say(format_args!("fablecart {}", version::OWN));
        return ExitCode::SUCCESS;
    }
    let rest = arguments.get(1..).unwrap_or_default();
    if arguments[0] == "run" && rest.first().is_some_and(|a| !a.starts_with("--")) {
        return match run_file(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        };
    }
    let option = |name: &str| rest.iter().position(|a| a == name).and_then(|i| rest.get(i + 1)).map(String::as_str);
    let result = match arguments.first().map(String::as_str) {
        Some("new") if !rest.is_empty() => new(Path::new(&rest[0]), option("--language").unwrap_or_default()),
        Some("build") => publish(),
        Some("run") => run(rest).map_err(|answer| if answer["frames"].is_null() { empty_report(answer) } else { answer }),
        Some("test") => test(rest),
        Some("renew") => renew(),
        // Called by setup, update and use.
        Some("prepare") => Places::find().and_then(|places| Ok(json!({ "ok": true, "prepared": player::prepare(&places, &install::Home::find()?) }))).map_err(|e| failure("prepare", e)),
        Some("login") => site::login(option("--site")),
        Some("logout") => site::logout(),
        Some("publish") => site::publish(option("--agreed")),
        Some(step @ ("setup" | "update" | "use" | "uninstall")) => {
            let first = rest.first().map(String::as_str);
            let act = |home: install::Home| match step {
                "setup" => home.setup(rest),
                "update" => home.update(first),
                "use" => home.switch(first),
                _ => home.uninstall(rest),
            };
            install::Home::find().and_then(act).map_err(|e| failure(step, e))
        }
        Some("play") => {
            // A cartridge of someone else is played as it is. Without one, it is the game of this folder.
            let given = rest.first().filter(|a| !a.starts_with("--")).map(PathBuf::from);
            let record = given.is_none();
            let cart = given.map_or_else(|| build().map(|(cart, _)| cart), |file| player::cartridge(&file).and_then(|()| check_version(&file)).map(|()| file).map_err(|e| failure("play", e)));
            // These options are about the page.
            let page = rest.iter().any(|a| ["--browser", "--port", "--load"].contains(&a.as_str()));
            let wrong = if page { None } else { install::other_processor() };
            let show = |cart: PathBuf| {
                let places = Places::find().map_err(|e| failure("play", e))?;
                let window = if page { None } else { player::window(Some(&cart), &places, record, None) };
                window.unwrap_or_else(|| player::serve(&cart, places, option("--port"), rest.iter().any(|a| a == "--load"), record).map_err(|e| failure("play", e)))
            };
            // Elsewhere than in a game, the menu of the console.
            let address = option("--site");
            let menu = if let Some(why) = wrong { Some(Err(failure("play", why))) } else if rest.len() == address.map_or(0, |_| 2) && !has_game() { Places::find().ok().and_then(|places| player::window(None, &places, false, address)) } else { None };
            menu.unwrap_or_else(|| cart.and_then(show))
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
