//! Replaces the scripts of a cartridge with their compiled form: the published game does not show its source.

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

/// `cart` is a cartridge made by `cart build`, `compiler` is compiler.wasm.
pub fn hide(cart: &[u8], compiler: &[u8]) -> Result<Vec<u8>, String> {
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
    let mut compiler = Compiler::new(compiler).map_err(|e| format!("the script compiler does not start: {e}"))?;
    let mut out = Vec::new();
    let mut copied = 0;
    for (start, end, name, content) in &sections {
        // Scripts of the game, and those that give access to its libraries.
        let Some(script) = name.strip_prefix("res:").filter(|n| n.ends_with(".ts") || libraries.contains(n)) else { continue };
        let compiled = compiler.run(script, content).map_err(|e| format!("{script}: {e}"))?.map_err(|e| format!("{script}: {e}"))?;
        out.extend(&cart[copied..*start]);
        crate::pack(&mut out, name, &[COMPILED, &compiled].concat());
        copied = *end;
    }
    out.extend(&cart[copied..]);
    Ok(out)
}
