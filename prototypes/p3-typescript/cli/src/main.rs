//! cart build GAME_DIR -o OUT.wasm --runtime RUNTIME.wasm --sdk SDK_DIR --tsc TSC
//!
//! Checks the types, blanks them out and packs the scripts in a copy of the
//! runtime. Neither Node nor a C compiler is involved.

use std::{fs, path::{Path, PathBuf}, process::{Command, ExitCode}};
use swc_common::{FileName, GLOBALS, Globals, SourceMap, errors::{DiagnosticBuilder, Emitter, Handler}, sync::Lrc};
use swc_ts_fast_strip::{Mode, Options, operate};

struct Args {
    game: PathBuf,
    out: PathBuf,
    runtime: PathBuf,
    sdk: PathBuf,
    tsc: PathBuf,
}

fn parse_args() -> Result<Args, String> {
    let mut list = std::env::args().skip(1);
    if list.next().as_deref() != Some("build") {
        return Err("usage: cart build GAME_DIR -o OUT.wasm --runtime FILE --sdk DIR --tsc FILE".into());
    }
    let (mut game, mut out, mut runtime, mut sdk, mut tsc) = (None, None, None, None, None);
    while let Some(arg) = list.next() {
        let slot = match arg.as_str() {
            "-o" => &mut out,
            "--runtime" => &mut runtime,
            "--sdk" => &mut sdk,
            "--tsc" => &mut tsc,
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}")),
            _ => {
                game = Some(PathBuf::from(arg));
                continue;
            }
        };
        *slot = Some(PathBuf::from(list.next().ok_or(format!("{arg} needs a value"))?));
    }
    let need = |value: Option<PathBuf>, name: &str| value.ok_or(format!("missing {name}"));
    Ok(Args {
        game: need(game, "GAME_DIR")?,
        out: need(out, "-o")?,
        runtime: need(runtime, "--runtime")?,
        sdk: need(sdk, "--sdk")?,
        tsc: need(tsc, "--tsc")?,
    })
}

/// Every script of the game, as a path relative to its folder.
fn scripts(root: &Path) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for entry in entries {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "ts") {
                let relative = path.strip_prefix(root).expect("inside root");
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    if found.iter().any(|f| f == "main.ts") { Ok(found) } else { Err("main.ts is missing".into()) }
}

/// Runs the TypeScript compiler. Returns its errors as `file:line:column: message`.
fn check_types(args: &Args, files: &[String]) -> Result<(), String> {
    let absolute = |p: &Path| fs::canonicalize(p).map_err(|e| format!("{}: {e}", p.display()));
    let output = Command::new(absolute(&args.tsc)?)
        .current_dir(&args.game)
        .args(["--noEmit", "--strict", "--pretty", "false", "--target", "es2023", "--lib", "es2023"])
        .args(["--module", "esnext", "--moduleResolution", "bundler", "--allowImportingTsExtensions"])
        // Only syntax that can be blanked out: line and column numbers survive.
        .args(["--erasableSyntaxOnly", "--verbatimModuleSyntax"])
        .args(files)
        .arg(absolute(&args.sdk.join("cart-sdk.d.ts"))?)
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

/// Appends one custom section named `res:PATH`.
fn pack(cart: &mut Vec<u8>, path: &str, content: &[u8]) {
    let name = format!("res:{path}");
    let mut body = Vec::new();
    leb(name.len(), &mut body);
    body.extend(name.as_bytes());
    body.extend(content);
    cart.push(0);
    leb(body.len(), cart);
    cart.extend(body);
}

fn build(args: &Args) -> Result<(), String> {
    let files = scripts(&args.game)?;
    check_types(args, &files)?;
    let mut cart = fs::read(&args.runtime).map_err(|e| format!("{}: {e}", args.runtime.display()))?;
    for file in &files {
        let source = fs::read_to_string(args.game.join(file)).map_err(|e| format!("{file}: {e}"))?;
        pack(&mut cart, file, strip_types(file, source)?.as_bytes());
    }
    fs::write(&args.out, &cart).map_err(|e| format!("{}: {e}", args.out.display()))?;
    println!("{}: {} files, {} bytes", args.out.display(), files.len(), cart.len());
    Ok(())
}

fn main() -> ExitCode {
    match parse_args().and_then(|args| build(&args)) {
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
