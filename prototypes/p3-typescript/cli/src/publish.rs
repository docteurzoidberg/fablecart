//! Makes the file to publish: comments are removed, pictures and maps are compressed, and the scripts are replaced
//! with their compiled form unless the source is open. It plays exactly the same.

use console_core::{card::{self, CARD}, compress, resources, sounds_without_comments, sprites_text::{self, Files, PNG_COLORS}};
use wasmi::{Caller, Engine, Instance, Linker, Memory, Module, Store, TypedFunc};
use wasmparser::{Parser, Payload};

/// What the runtime expects before a compiled script.
const COMPILED: &[u8] = b"FQJS";

/// The script engine, in its own WebAssembly module: nothing depends on the computer that builds the game.
struct Compiler {
    store: Store<()>,
    memory: Memory,
    reserve: TypedFunc<u32, u32>,
    compile: TypedFunc<(u32, u32, u32), i32>,
    result: TypedFunc<(), u32>,
}

impl Compiler {
    fn new(wasm: &[u8]) -> Result<Self, wasmi::Error> {
        let engine = Engine::default();
        let mut store = Store::new(&engine, ());
        let mut linker = Linker::new(&engine);
        // Its clock and its random numbers: compiling the same game twice gives the same file.
        linker.func_wrap("console_v0", "frame", |_: Caller<'_, ()>| 0i32)?;
        linker.func_wrap("console_v0", "random", |_: Caller<'_, ()>| 0i32)?;
        let instance: Instance = linker.instantiate_and_start(&mut store, &Module::new(&engine, wasm)?)?;
        let memory = instance.get_memory(&store, "memory").ok_or_else(|| wasmi::Error::new("the script compiler has no memory"))?;
        let reserve = instance.get_typed_func(&store, "reserve")?;
        let compile = instance.get_typed_func(&store, "compile")?;
        let result = instance.get_typed_func(&store, "result")?;
        Ok(Self { store, memory, reserve, compile, result })
    }

    /// Copies a block into the module, with a zero after it.
    fn give(&mut self, bytes: &[u8]) -> Result<u32, wasmi::Error> {
        let at = self.reserve.call(&mut self.store, bytes.len() as u32 + 1)?;
        self.memory.write(&mut self.store, at as usize, &[bytes, &[0]].concat())?;
        Ok(at)
    }

    fn run(&mut self, name: &str, source: &[u8]) -> Result<Result<Vec<u8>, String>, wasmi::Error> {
        let (name, script) = (self.give(name.as_bytes())?, self.give(source)?);
        let answer = self.compile.call(&mut self.store, (name, script, source.len() as u32))?;
        let at = self.result.call(&mut self.store, ())? as usize;
        // An error message has its length with a minus sign, minus one more.
        let size = if answer < 0 { !answer } else { answer } as usize;
        let mut bytes = vec![0; size];
        self.memory.read(&self.store, at, &mut bytes)?;
        Ok(if answer < 0 { Err(String::from_utf8_lossy(&bytes).into_owned()) } else { Ok(bytes) })
    }
}

/// A file as it is published, or nothing when it does not change. `lean` holds the ones that the console reads by itself.
fn published(path: &str, content: &[u8], lean: &Files) -> Option<Vec<u8>> {
    let text = || String::from_utf8_lossy(content);
    match lean.get(path) {
        Some(content) => Some(compress(content)),
        // A page and a site read it too: it stays a plain text.
        None if path == CARD => Some(card::without_comments(&text()).into_bytes()),
        None if path == PNG_COLORS => Some(compress(content)),
        // The other texts of a game are its sounds.
        None if path.ends_with(".txt") => Some(sounds_without_comments(&text()).into_bytes()),
        None => None,
    }
}

/// `cart` is a cartridge made by `cart build` or `cart pack`. With `compiler`, which is compiler.wasm, its scripts are compiled.
pub fn publish(cart: &[u8], compiler: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let mut sections = Vec::new();
    let mut end = 8usize;
    for payload in Parser::new(0).parse_all(cart) {
        let payload = payload.map_err(|e| e.to_string())?;
        if let Payload::CustomSection(section) = &payload {
            sections.push((end, section.range().end as usize, section.name(), section.data()));
        }
        if let Some((_, range)) = payload.as_section() {
            end = range.end as usize;
        }
    }
    let libraries: Vec<&str> = sections.iter().filter_map(|s| s.2.strip_prefix("lib:")).collect();
    let lean = sprites_text::without_comments(&resources(cart));
    let start = |wasm| Compiler::new(wasm).map_err(|e| format!("the script compiler does not start: {e}"));
    let mut compiler = compiler.map(start).transpose()?;
    let mut out = Vec::new();
    let mut copied = 0;
    for (start, end, name, content) in &sections {
        let Some(path) = name.strip_prefix("res:") else { continue };
        // Scripts of the game, and those that give access to its libraries.
        let script = path.ends_with(".ts") || libraries.contains(&path);
        let changed = match &mut compiler {
            Some(compiler) if script => {
                let compiled = compiler.run(path, content).map_err(|e| format!("{path}: {e}"))?.map_err(|e| format!("{path}: {e}"))?;
                Some([COMPILED, &compiled].concat())
            }
            _ => published(path, content, &lean),
        };
        if let Some(changed) = changed {
            out.extend(&cart[copied..*start]);
            crate::pack(&mut out, name, &changed);
            copied = *end;
        }
    }
    out.extend(&cart[copied..]);
    Ok(out)
}
