//! cart build GAME_DIR -o OUT.wasm --runtime RUNTIME.wasm --sdk SDK_DIR --tsc TSC [--libraries DIR]
//! cart pack GAME.wasm -o OUT.wasm --libraries DIR
//!
//! `build` makes a cartridge from TypeScript, `pack` from a compiled program (Rust, C...).
//! Both add the libraries that the game imports: DIR holds NAME.wasm and NAME.d.ts for each.
//!
//! Checks the types, blanks them out and packs the scripts in a copy of the
//! runtime. Neither Node nor a C compiler is involved.

use std::{fs, path::{Path, PathBuf}, process::{Command, ExitCode}};
use swc_common::{FileName, GLOBALS, Globals, SourceMap, errors::{DiagnosticBuilder, Emitter, Handler}, sync::Lrc};
use swc_ts_fast_strip::{Mode, Options, operate};
use wasmparser::{ExternalKind, Parser, Payload};

struct Args {
    command: String,
    game: PathBuf,
    out: PathBuf,
    runtime: PathBuf,
    sdk: PathBuf,
    tsc: PathBuf,
    libraries: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut list = std::env::args().skip(1);
    let command = list.next().unwrap_or_default();
    if !["build", "pack"].contains(&command.as_str()) {
        return Err("usage: cart build GAME_DIR -o OUT.wasm --runtime FILE --sdk DIR --tsc FILE [--libraries DIR]\n       cart pack GAME.wasm -o OUT.wasm --libraries DIR".into());
    }
    let (mut game, mut out, mut runtime, mut sdk, mut tsc, mut libraries) = (None, None, None, None, None, None);
    while let Some(arg) = list.next() {
        let slot = match arg.as_str() {
            "-o" => &mut out,
            "--runtime" => &mut runtime,
            "--sdk" => &mut sdk,
            "--tsc" => &mut tsc,
            "--libraries" => &mut libraries,
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}")),
            _ => {
                game = Some(PathBuf::from(arg));
                continue;
            }
        };
        *slot = Some(PathBuf::from(list.next().ok_or(format!("{arg} needs a value"))?));
    }
    let need = |value: Option<PathBuf>, name: &str| value.ok_or(format!("missing {name}"));
    let needed = |value, name| if command == "build" { need(value, name) } else { Ok(PathBuf::new()) };
    Ok(Args {
        game: need(game, "the game")?,
        out: need(out, "-o")?,
        runtime: needed(runtime, "--runtime")?,
        sdk: needed(sdk, "--sdk")?,
        tsc: needed(tsc, "--tsc")?,
        libraries,
        command,
    })
}

/// Files that a game can read: sounds and WAV samples.
const DATA: [&str; 2] = ["txt", "wav"];

/// Every file of the game with one of these extensions, as a path relative to its folder.
fn files(root: &Path, extensions: &[&str]) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for entry in entries {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| extensions.iter().any(|x| e == *x)) {
                let relative = path.strip_prefix(root).expect("inside root");
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Runs the TypeScript compiler. Returns its errors as `file:line:column: message`.
fn check_types(args: &Args, files: &[String], libraries: &[Library]) -> Result<(), String> {
    let absolute = |p: &Path| fs::canonicalize(p).map_err(|e| format!("{}: {e}", p.display()));
    let output = Command::new(absolute(&args.tsc)?)
        .current_dir(&args.game)
        .args(["--noEmit", "--strict", "--pretty", "false", "--target", "es2023", "--lib", "es2023"])
        .args(["--module", "esnext", "--moduleResolution", "bundler", "--allowImportingTsExtensions"])
        // Only syntax that can be blanked out: line and column numbers survive.
        .args(["--erasableSyntaxOnly", "--verbatimModuleSyntax"])
        .args(files)
        .arg(absolute(&args.sdk.join("cart-sdk.d.ts"))?)
        .args(libraries.iter().map(|l| absolute(&l.types)).collect::<Result<Vec<_>, _>>()?)
        .output()
        .map_err(|e| format!("cannot run {}: {e}", args.tsc.display()))?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
    Err(text.lines().map(clickable).collect::<Vec<_>>().join("\n"))
}

/// `main.ts(3,5): error` becomes `main.ts:3:5: error`.
fn clickable(line: &str) -> String {
    let convert = || {
        let (place, message) = line.split_once("): ")?;
        let (file, position) = place.rsplit_once('(')?;
        let (row, column) = position.split_once(',')?;
        Some(format!("{file}:{row}:{column}: {message}"))
    };
    convert().unwrap_or_else(|| line.to_owned())
}

struct Silent;
impl Emitter for Silent {
    fn emit(&mut self, _: &mut DiagnosticBuilder<'_>) {}
}

/// Replaces the types with spaces.
fn strip_types(name: &str, source: String) -> Result<String, String> {
    let map: Lrc<SourceMap> = Lrc::default();
    let handler = Handler::with_emitter(true, false, Box::new(Silent));
    let options = Options {
        module: Some(true),
        filename: Some(FileName::Custom(name.into()).to_string()),
        mode: Mode::StripOnly,
        ..Default::default()
    };
    GLOBALS
        .set(&Globals::new(), || operate(&map, &handler, source, options))
        .map(|output| output.code)
        .map_err(|e| format!("{name}: {}", e.message))
}

fn leb(mut value: usize, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            return out.push(byte);
        }
        out.push(byte | 0x80);
    }
}

/// Appends one custom section: `res:PATH` for a file, `lib:NAME` for a library.
fn pack(cart: &mut Vec<u8>, name: &str, content: &[u8]) {
    let mut body = Vec::new();
    leb(name.len(), &mut body);
    body.extend(name.as_bytes());
    body.extend(content);
    cart.push(0);
    leb(body.len(), cart);
    cart.extend(body);
}

struct Library {
    name: String,
    types: PathBuf,
    wasm: Vec<u8>,
}

/// The libraries of a folder: every `NAME.wasm`, in alphabetical order.
fn libraries(folder: Option<&Path>) -> Result<Vec<Library>, String> {
    let Some(folder) = folder else { return Ok(vec![]) };
    let error = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).map_err(error)? {
        let path = entry.map_err(error)?.path();
        if path.extension().is_some_and(|e| e == "wasm") {
            let name = path.file_stem().expect("has an extension").to_string_lossy().into_owned();
            found.push(Library { name, types: path.with_extension("d.ts"), wasm: fs::read(&path).map_err(error)? });
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

/// Names of the functions that a library offers.
fn functions(library: &Library) -> Result<Vec<String>, String> {
    let error = |e: wasmparser::BinaryReaderError| format!("library {}: {e}", library.name);
    let mut names = Vec::new();
    for payload in Parser::new(0).parse_all(&library.wasm) {
        if let Payload::ExportSection(exports) = payload.map_err(error)? {
            for export in exports {
                let export = export.map_err(error)?;
                if export.kind == ExternalKind::Func {
                    names.push(export.name.to_owned());
                }
            }
        }
    }
    Ok(names)
}

/// Script module that gives the functions of a library their names.
fn glue(library: &Library) -> Result<String, String> {
    let mut text = String::from("import { libraryFunction } from \"cart-sdk\";\n");
    for name in functions(library)? {
        text += &format!("export const {name} = libraryFunction(\"{}.{name}\");\n", library.name);
    }
    Ok(text)
}

/// Whether a script imports this module.
fn imports(script: &str, module: &str) -> bool {
    [format!("from \"{module}\""), format!("from '{module}'")].iter().any(|text| script.contains(text))
}

fn build(args: &Args) -> Result<(), String> {
    let scripts = files(&args.game, &["ts"])?;
    if !scripts.iter().any(|f| f == "main.ts") {
        return Err("main.ts is missing".into());
    }
    let data = files(&args.game, &DATA)?;
    let libraries = libraries(args.libraries.as_deref())?;
    check_types(args, &scripts, &libraries)?;
    let mut cart = fs::read(&args.runtime).map_err(|e| format!("{}: {e}", args.runtime.display()))?;
    let mut sources = Vec::new();
    for file in &scripts {
        let source = fs::read_to_string(args.game.join(file)).map_err(|e| format!("{file}: {e}"))?;
        sources.push(strip_types(file, source)?);
        pack(&mut cart, &format!("res:{file}"), sources[sources.len() - 1].as_bytes());
    }
    for file in &data {
        let content = fs::read(args.game.join(file)).map_err(|e| format!("{file}: {e}"))?;
        pack(&mut cart, &format!("res:{file}"), &content);
    }
    let mut packed = format!("{} files", scripts.len() + data.len());
    for library in libraries.iter().filter(|l| sources.iter().any(|s| imports(s, &l.name))) {
        pack(&mut cart, &format!("res:{}", library.name), glue(library)?.as_bytes());
        pack(&mut cart, &format!("lib:{}", library.name), &library.wasm);
        packed += &format!(" + {}", library.name);
    }
    finish(args, &cart, &packed)
}

/// Adds the libraries that a compiled program imports.
fn pack_program(args: &Args) -> Result<(), String> {
    let mut cart = fs::read(&args.game).map_err(|e| format!("{}: {e}", args.game.display()))?;
    let error = |e: wasmparser::BinaryReaderError| format!("{}: {e}", args.game.display());
    let mut wanted = Vec::new();
    for payload in Parser::new(0).parse_all(&cart) {
        if let Payload::ImportSection(section) = payload.map_err(error)? {
            for import in section.into_imports() {
                wanted.push(import.map_err(error)?.module.to_owned());
            }
        }
    }
    let mut packed = String::from("program");
    for library in libraries(args.libraries.as_deref())?.iter().filter(|l| wanted.contains(&l.name)) {
        pack(&mut cart, &format!("lib:{}", library.name), &library.wasm);
        packed += &format!(" + {}", library.name);
    }
    finish(args, &cart, &packed)
}

fn finish(args: &Args, cart: &[u8], packed: &str) -> Result<(), String> {
    fs::write(&args.out, cart).map_err(|e| format!("{}: {e}", args.out.display()))?;
    println!("{}: {packed}, {} bytes", args.out.display(), cart.len());
    Ok(())
}

fn main() -> ExitCode {
    match parse_args().and_then(|args| if args.command == "pack" { pack_program(&args) } else { build(&args) }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stripping_keeps_every_position() {
        let source = "const a: number = 1;\ninterface P { x: number }\nexport const é = (p: P): number => p.x as number; throw a!;\n";
        let output = strip_types("t.ts", source.into()).unwrap();
        assert_eq!(output.lines().count(), source.lines().count());
        let column = |text: &str| text.lines().nth(2).unwrap().chars().position(|c| c == 't');
        assert_eq!(column(&output.replace("export", "expor_")), column(&source.replace("export", "expor_").replace("number", "______")));
        assert!(!output.contains("number"));
    }

    #[test]
    fn errors_become_clickable() {
        assert_eq!(clickable("a/b.ts(3,5): error TS1: no (x): y"), "a/b.ts:3:5: error TS1: no (x): y");
        assert_eq!(clickable("  detail"), "  detail");
    }
}
