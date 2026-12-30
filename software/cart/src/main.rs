//! cart build GAME_DIR -o OUT.wasm --runtime RUNTIME.wasm --sdk SDK_DIR --tsc TSC [--libraries DIR] [--console VERSION]
//! cart pack GAME.wasm -o OUT.wasm --libraries DIR [--files GAME_DIR] [--console VERSION]
//! cart publish CART.wasm -o OUT.wasm [--compiler COMPILER.wasm]
//!
//! `build` makes a cartridge from TypeScript, `pack` from a compiled program (Rust, C...).
//! Both add the libraries that the game imports: DIR holds NAME.wasm and NAME.d.ts for each, and NAME.js
//! for the functions that scripts call in another way than with numbers.
//! Both check the sprite files and the `cart.txt` of GAME_DIR, and add the pictures.
//! With --console, both note in the cartridge which version of the console made it.
//! `publish` makes the same game without its comments, with its pictures compressed. With the compiler, its scripts are
//! compiled: nobody can read its source.
//!
//! Checks the types, blanks them out and packs the scripts in a copy of the
//! runtime. Neither Node nor a C compiler is involved.

mod pictures;
mod publish;

use console_core::card::{CARD, Card, MADE_WITH};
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
    files: Option<PathBuf>,
    compiler: Option<PathBuf>,
    console: Option<String>,
}

fn parse_args() -> Result<Args, String> {
    let mut list = std::env::args().skip(1);
    let command = list.next().unwrap_or_default();
    if !["build", "pack", "publish"].contains(&command.as_str()) {
        return Err("usage: cart build GAME_DIR -o OUT.wasm --runtime FILE --sdk DIR --tsc FILE [--libraries DIR] [--console VERSION]\n       cart pack GAME.wasm -o OUT.wasm --libraries DIR [--files GAME_DIR] [--console VERSION]\n       cart publish CART.wasm -o OUT.wasm [--compiler FILE]".into());
    }
    let (mut game, mut out, mut runtime, mut sdk, mut tsc, mut libraries, mut data, mut compiler) = (None, None, None, None, None, None, None, None);
    let mut console = None;
    while let Some(arg) = list.next() {
        if arg == "--console" {
            console = Some(list.next().ok_or("--console needs a value")?);
            continue;
        }
        let slot = match arg.as_str() {
            "-o" => &mut out,
            "--runtime" => &mut runtime,
            "--sdk" => &mut sdk,
            "--tsc" => &mut tsc,
            "--libraries" => &mut libraries,
            "--files" => &mut data,
            "--compiler" => &mut compiler,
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
        files: data,
        compiler,
        console,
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
    let absolute = |p: &Path| std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()));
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
    /// Functions written for scripts, over those of the program.
    script: String,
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
            let script = path.with_extension("js");
            let script = if script.exists() { fs::read_to_string(script).map_err(error)? } else { String::new() };
            found.push(Library { name, types: path.with_extension("d.ts"), wasm: fs::read(&path).map_err(error)?, script });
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
    let mut text = if library.script.is_empty() { String::from("import { libraryFunction } from \"cart-sdk\";\n") } else { library.script.clone() };
    for name in functions(library)?.iter().filter(|name| !library.script.contains(&format!("export function {name}("))) {
        text += &format!("export const {name} = libraryFunction(\"{}.{name}\");\n", library.name);
    }
    Ok(text)
}

/// Whether a script imports this module.
fn imports(script: &str, module: &str) -> bool {
    [format!("from \"{module}\""), format!("from '{module}'")].iter().any(|text| script.contains(text))
}

/// Checks the card and the sprite files, packs the card and the converted PNG files, and prints the warnings.
fn add_pictures(cart: &mut Vec<u8>, folder: &Path, data: &[String]) -> Result<pictures::Pictures, String> {
    let texts: Vec<String> = data.iter().filter(|f| f.ends_with(".txt")).cloned().collect();
    let text = fs::read_to_string(folder.join(CARD)).ok();
    let card = text.as_deref().map(console_core::card::parse).transpose()?;
    // The pictures of the card are not in the game itself.
    let own = |file: &String| card.as_ref().is_some_and(|c| [&c.icon, &c.cover].contains(&file));
    let images: Vec<String> = files(folder, &["png"])?.into_iter().filter(|f| !own(f) || sprites_name(folder, &texts, f)).collect();
    let found = pictures::read(folder, &texts, &images)?;
    if let (Some(text), Some(card)) = (&text, &card) {
        add_card(cart, folder, text, card, &found).map_err(|e| format!("{CARD}: {e}"))?;
    }
    for (file, content) in &found.converted {
        pack(cart, &format!("res:{file}"), content);
    }
    for warning in &found.warnings {
        println!("warning: {warning}");
    }
    Ok(found)
}

/// Whether a sprite file names this picture.
fn sprites_name(folder: &Path, texts: &[String], picture: &str) -> bool {
    let sprites = texts.iter().filter(|t| console_core::sprites_text::is_sprite_file(t));
    sprites.filter_map(|t| fs::read_to_string(folder.join(t)).ok()).any(|t| console_core::sprites_text::named_files(&t).iter().any(|n| n == picture))
}

/// Packs `cart.txt`, and its two pictures. A star in a name keeps it apart from the files of the game.
fn add_card(cart: &mut Vec<u8>, folder: &Path, text: &str, card: &Card, pictures: &pictures::Pictures) -> Result<(), String> {
    if card.title.is_empty() {
        println!("warning: {CARD}: the game has no title");
    }
    pack(cart, &format!("res:{CARD}"), text.as_bytes());
    if !card.icon.is_empty() {
        let icon = if card.icon.ends_with(".png") { pictures::file(folder, "icon", &card.icon, None)? } else { pictures.icon(&card.icon)? };
        pack(cart, "res:*icon.png", &icon);
    }
    if !card.cover.is_empty() {
        pack(cart, "res:*cover.png", &pictures::file(folder, "cover", &card.cover, Some((320, 240)))?);
    }
    Ok(())
}

fn build(args: &Args) -> Result<(), String> {
    let scripts = files(&args.game, &["ts"])?;
    if !scripts.iter().any(|f| f == "main.ts" || f == "src/main.ts") {
        return Err("src/main.ts is missing".into());
    }
    let mut data = files(&args.game, &DATA)?;
    data.retain(|f| f != CARD);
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
    let pictures = add_pictures(&mut cart, &args.game, &data)?;
    let mut packed = format!("{} files", scripts.len() + data.len() + pictures.converted.len());
    for library in libraries.iter().filter(|l| sources.iter().any(|s| imports(s, &l.name))) {
        pack(&mut cart, &format!("res:{}", library.name), glue(library)?.as_bytes());
        pack(&mut cart, &format!("lib:{}", library.name), &library.wasm);
        packed += &format!(" + {}", library.name);
    }
    sign(args, &mut cart);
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
    if let Some(folder) = &args.files {
        let texts = files(folder, &["txt"])?;
        let pictures = add_pictures(&mut cart, folder, &texts)?;
        for (file, content) in &pictures.texts {
            pack(&mut cart, &format!("res:{file}"), content);
        }
        packed += &format!(" + {} files", pictures.texts.len() + pictures.converted.len());
    }
    for library in libraries(args.libraries.as_deref())?.iter().filter(|l| wanted.contains(&l.name)) {
        pack(&mut cart, &format!("lib:{}", library.name), &library.wasm);
        packed += &format!(" + {}", library.name);
    }
    sign(args, &mut cart);
    finish(args, &cart, &packed)
}

/// Notes which version of the console makes this cartridge.
fn sign(args: &Args, cart: &mut Vec<u8>) {
    if let Some(version) = &args.console {
        pack(cart, &format!("res:{MADE_WITH}"), version.as_bytes());
    }
}

/// Makes the file that a player receives.
fn publish_game(args: &Args) -> Result<(), String> {
    let read = |path: &Path| fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
    let compiler = args.compiler.as_deref().map(read).transpose()?;
    finish(args, &publish::publish(&read(&args.game)?, compiler.as_deref())?, "ready to publish")
}

fn finish(args: &Args, cart: &[u8], packed: &str) -> Result<(), String> {
    fs::write(&args.out, cart).map_err(|e| format!("{}: {e}", args.out.display()))?;
    println!("{}: {packed}, {} bytes", args.out.display(), cart.len());
    Ok(())
}

fn main() -> ExitCode {
    let run = |args: Args| match args.command.as_str() {
        "pack" => pack_program(&args),
        "publish" => publish_game(&args),
        _ => build(&args),
    };
    match parse_args().and_then(run) {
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
