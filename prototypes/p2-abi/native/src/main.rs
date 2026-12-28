//! Headless host: runs a cartridge without a window and reports frame hashes.
//!
//! headless CART.wasm [--frames N] [--inputs FILE] [--hashes FILE] [--png FILE]
//!          [--save-at N --save FILE] [--load FILE] [--rewind-to N] [--history]
//!
//! --frames is the number of the last frame, also after --load.
//! --rewind-to saves at frame N, plays to the end, goes back and checks the replay.
//! --history measures what keeping every frame in memory would cost.

use console_core::{Console, HEIGHT, InputScript, MAX_TRANSFER, Prepared, STATE_GLOBAL, WIDTH, prepare, resources, state};
use std::{collections::HashMap, error::Error, fmt, fs, sync::Arc, time::{Duration, Instant}};
use wasmtime::{Caller, Config, Engine, Extern, Global, InstancePre, Linker, Memory, Module, Store, Trap, TypedFunc, Val, ValType};

const TICK: Duration = Duration::from_millis(50);
/// A single call into the cartridge may last about two seconds.
const CALL_BUDGET: u64 = 40;

struct Args {
    cart: String,
    frames: u32,
    inputs: Option<String>,
    hashes: Option<String>,
    png: Option<String>,
    save: Option<String>,
    save_at: Option<u32>,
    load: Option<String>,
    rewind_to: Option<u32>,
    history: bool,
}

fn number(option: &str, value: String) -> Result<u32, String> {
    value.parse().map_err(|_| format!("{option} needs a number"))
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        cart: String::new(), frames: 600, inputs: None, hashes: None, png: None,
        save: None, save_at: None, load: None, rewind_to: None, history: false,
    };
    let mut list = std::env::args().skip(1);
    while let Some(arg) = list.next() {
        let mut value = || list.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--frames" => args.frames = number(&arg, value()?)?,
            "--save-at" => args.save_at = Some(number(&arg, value()?)?),
            "--rewind-to" => args.rewind_to = Some(number(&arg, value()?)?),
            "--save" => args.save = Some(value()?),
            "--load" => args.load = Some(value()?),
            "--history" => args.history = true,
            "--inputs" => args.inputs = Some(value()?),
            "--hashes" => args.hashes = Some(value()?),
            "--png" => args.png = Some(value()?),
            _ if arg.starts_with("--") => return Err(format!("unknown option {arg}")),
            _ => args.cart = arg,
        }
    }
    if args.cart.is_empty() { Err("missing cartridge path".into()) } else { Ok(args) }
}

/// Message sent by the cartridge itself through `fail`.
#[derive(Debug)]
struct CartridgeFailure(String);

impl fmt::Display for CartridgeFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for CartridgeFailure {}

/// Copies a block out of cartridge memory. Out of bounds or oversized blocks stop the cartridge.
fn block(caller: &mut Caller<'_, Console>, ptr: i32, len: i32) -> wasmtime::Result<Vec<u8>> {
    let Some(Extern::Memory(memory)) = caller.get_export("memory") else {
        return Err(wasmtime::Error::msg("the cartridge does not export its memory"));
    };
    let (ptr, len) = (ptr as u32 as usize, len as u32 as usize);
    if len > MAX_TRANSFER {
        return Err(wasmtime::Error::msg(format!("block of {len} bytes, the limit is {MAX_TRANSFER}")));
    }
    let bytes = memory.data(&caller).get(ptr..ptr + len);
    Ok(bytes.ok_or_else(|| wasmtime::Error::msg("block outside of cartridge memory"))?.to_vec())
}

type Files = HashMap<String, Vec<u8>>;

fn abi(engine: &Engine, files: Files) -> wasmtime::Result<Linker<Console>> {
    type C<'a> = Caller<'a, Console>;
    const M: &str = "console_v0";
    let mut l = Linker::new(engine);
    l.func_wrap(M, "clear", |mut c: C, color: i32| c.data_mut().clear(color))?;
    l.func_wrap(M, "set_color", |mut c: C, index: i32, rgb: i32| c.data_mut().set_color(index, rgb))?;
    l.func_wrap(M, "rect", |mut c: C, x: i32, y: i32, w: i32, h: i32, color: i32| c.data_mut().rect(x, y, w, h, color))?;
    l.func_wrap(M, "sprite", |mut c: C, id: i32, x: i32, y: i32, flags: i32| c.data_mut().sprite(id, x, y, flags))?;
    l.func_wrap(M, "button", |c: C, button: i32| c.data().button(button))?;
    l.func_wrap(M, "button_pressed", |c: C, button: i32| c.data().button_pressed(button))?;
    l.func_wrap(M, "frame", |c: C| c.data().frame())?;
    l.func_wrap(M, "random", |mut c: C| c.data_mut().random())?;
    l.func_wrap(M, "sprite_ex", |mut c: C, image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32| c.data_mut().sprite_ex(image, x, y, flags, priority, angle, zoom))?;
    l.func_wrap(M, "draw_to", |mut c: C, plane: i32| c.data_mut().draw_to(plane))?;
    l.func_wrap(M, "plane_off", |mut c: C, plane: i32| c.data_mut().plane_off(plane))?;
    l.func_wrap(M, "plane_bitmap", |mut c: C, plane: i32| c.data_mut().plane_bitmap(plane))?;
    l.func_wrap(M, "plane_tiles", |mut c: C, plane: i32, columns: i32, rows: i32, size: i32| c.data_mut().plane_tiles(plane, columns, rows, size))?;
    l.func_wrap(M, "set_tile", |mut c: C, plane: i32, column: i32, row: i32, image: i32, flags: i32| c.data_mut().set_tile(plane, column, row, image, flags))?;
    l.func_wrap(M, "tile", |mut c: C, plane: i32, column: i32, row: i32| c.data_mut().tile(plane, column, row))?;
    l.func_wrap(M, "scroll", |mut c: C, plane: i32, x: i32, y: i32| c.data_mut().scroll(plane, x, y))?;
    l.func_wrap(M, "scroll_line", |mut c: C, plane: i32, line: i32, offset: i32| c.data_mut().scroll_line(plane, line, offset))?;
    l.func_wrap(M, "transform", |mut c: C, plane: i32, x: f32, y: f32, angle: f32, zoom: f32| c.data_mut().transform(plane, x, y, angle, zoom))?;
    l.func_wrap(M, "floor", |mut c: C, plane: i32, x: f32, y: f32, angle: f32, height: f32, horizon: i32| c.data_mut().floor(plane, x, y, angle, height, horizon))?;
    l.func_wrap(M, "set_map", |mut c: C, plane: i32, ptr: i32, len: i32| {
        let cells = block(&mut c, ptr, len)?;
        wasmtime::Result::Ok(i32::from(c.data_mut().set_map(plane, &cells)))
    })?;
    l.func_wrap(M, "load_image", |mut c: C, id: i32, w: i32, h: i32, ptr: i32, len: i32| {
        let pixels = block(&mut c, ptr, len)?;
        wasmtime::Result::Ok(i32::from(c.data_mut().load_image(id, w, h, &pixels)))
    })?;
    l.func_wrap(M, "text", |mut c: C, ptr: i32, len: i32, x: i32, y: i32, color: i32| {
        let bytes = block(&mut c, ptr, len)?;
        c.data_mut().text(&bytes, x, y, color);
        wasmtime::Result::Ok(())
    })?;
    l.func_wrap(M, "log", |mut c: C, ptr: i32, len: i32| {
        let bytes = block(&mut c, ptr, len)?;
        c.data_mut().log(&bytes);
        wasmtime::Result::Ok(())
    })?;
    l.func_wrap(M, "fail", |mut c: C, ptr: i32, len: i32| -> wasmtime::Result<()> {
        let message = String::from_utf8_lossy(&block(&mut c, ptr, len)?).into_owned();
        Err(CartridgeFailure(message).into())
    })?;
    let files = Arc::new(files);
    let list = files.clone();
    l.func_wrap(M, "resource_size", move |mut c: C, name: i32, name_len: i32| {
        let name = String::from_utf8_lossy(&block(&mut c, name, name_len)?).into_owned();
        wasmtime::Result::Ok(list.get(&name).map_or(-1, |file| file.len() as i32))
    })?;
    l.func_wrap(M, "resource_read", move |mut c: C, name: i32, name_len: i32, ptr: i32, len: i32| {
        let name = String::from_utf8_lossy(&block(&mut c, name, name_len)?).into_owned();
        let Some(file) = files.get(&name) else { return wasmtime::Result::Ok(-1) };
        let Some(Extern::Memory(memory)) = c.get_export("memory") else {
            return Err(wasmtime::Error::msg("the cartridge does not export its memory"));
        };
        let count = file.len().min(len as u32 as usize);
        memory.write(&mut c, ptr as u32 as usize, &file[..count])?;
        Ok(count as i32)
    })?;
    Ok(l)
}

fn describe(error: wasmtime::Error, place: &str) -> String {
    if let Some(failure) = error.downcast_ref::<CartridgeFailure>() {
        return format!("cartridge error in {place}: {failure}");
    }
    match error.downcast_ref::<Trap>() {
        Some(Trap::Interrupt) => format!("timeout: the cartridge did not return from {place}"),
        _ => format!("cartridge error in {place}: {error:#}"),
    }
}

/// A cartridge ready to run, and its running instance.
struct Machine {
    pre: InstancePre<Console>,
    cart_id: u64,
    global_count: usize,
    live: Live,
}

struct Live {
    store: Store<Console>,
    init: TypedFunc<(), ()>,
    update: TypedFunc<(), ()>,
    memory: Memory,
    globals: Vec<Global>,
}

impl Live {
    fn new(pre: &InstancePre<Console>, global_count: usize, console: Console) -> wasmtime::Result<Self> {
        let mut store = Store::new(pre.module().engine(), console);
        store.set_epoch_deadline(CALL_BUDGET);
        let instance = pre.instantiate(&mut store)?;
        let memory = instance
            .get_memory(&mut store, "memory")
            .ok_or_else(|| wasmtime::Error::msg("the cartridge does not export its memory"))?;
        let init = instance.get_typed_func(&mut store, "init")?;
        let update = instance.get_typed_func(&mut store, "update")?;
        let globals = (0..global_count)
            .map(|i| instance.get_global(&mut store, &format!("{STATE_GLOBAL}{i}")).expect("added by prepare"))
            .collect();
        Ok(Self { store, init, update, memory, globals })
    }
}

impl Machine {
    fn start(cart: &[u8]) -> Result<Self, Box<dyn Error>> {
        let Prepared { wasm, globals } = prepare(cart)?;
        let mut config = Config::new();
        config.epoch_interruption(true);
        let engine = Engine::new(&config)?;
        let ticker = engine.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(TICK);
            ticker.increment_epoch();
        });
        let module = Module::new(&engine, wasm)?;
        let pre = abi(&engine, resources(cart))?.instantiate_pre(&module).map_err(|e| describe(e, "loading"))?;
        let mut live = Live::new(&pre, globals.len(), Console::new()).map_err(|e| describe(e, "loading"))?;
        let result = live.init.clone().call(&mut live.store, ());
        eprint!("{}", live.store.data_mut().take_log());
        result.map_err(|e| describe(e, "init"))?;
        Ok(Self { pre, cart_id: state::cart_id(cart), global_count: globals.len(), live })
    }

    fn console(&self) -> &Console {
        self.live.store.data()
    }

    fn frame(&mut self, script: &InputScript) -> Result<(), String> {
        let Live { store, update, .. } = &mut self.live;
        let frame = store.data().frame() as u32;
        store.data_mut().begin_frame(script.buttons(frame));
        store.set_epoch_deadline(CALL_BUDGET);
        let result = update.call(&mut *store, ());
        eprint!("{}", store.data_mut().take_log());
        result.map_err(|e| describe(e, &format!("update, frame {frame}")))?;
        store.data_mut().end_frame();
        Ok(())
    }

    fn save(&mut self) -> Vec<u8> {
        let Live { store, memory, globals, .. } = &mut self.live;
        let globals: Vec<u64> = globals
            .iter()
            .map(|global| match global.get(&mut *store) {
                Val::I32(v) => u64::from(v as u32),
                Val::I64(v) => v as u64,
                Val::F32(bits) => u64::from(bits),
                Val::F64(bits) => bits,
                _ => unreachable!("refused by prepare"),
            })
            .collect();
        state::encode(self.cart_id, store.data(), &globals, memory.data(&*store))
    }

    /// Memory can only grow, so the state goes into a fresh instance.
    fn load(&mut self, file: &[u8]) -> Result<(), Box<dyn Error>> {
        let state = state::decode(self.cart_id, file)?;
        if state.globals.len() != self.global_count {
            return Err("this save state is damaged".into());
        }
        let mut live = Live::new(&self.pre, self.global_count, Console::new())?;
        let missing = state.memory.len().saturating_sub(live.memory.data_size(&live.store));
        live.memory.grow(&mut live.store, (missing / 65536) as u64)?;
        live.memory.write(&mut live.store, 0, &state.memory)?;
        for (global, bits) in live.globals.iter().zip(state.globals) {
            let value = match global.ty(&live.store).content() {
                ValType::I32 => Val::I32(bits as u32 as i32),
                ValType::I64 => Val::I64(bits as i64),
                ValType::F32 => Val::F32(bits as u32),
                _ => Val::F64(bits),
            };
            global.set(&mut live.store, value)?;
        }
        // Last: loading the instance may have called the console.
        *live.store.data_mut() = state.console;
        self.live = live;
        Ok(())
    }
}

/// Cost of keeping every frame: memory pages that changed since the previous one.
#[derive(Default)]
struct History {
    previous: Vec<u8>,
    changed: usize,
    frames: u32,
    time: Duration,
}

impl History {
    fn record(&mut self, memory: &[u8]) {
        let started = Instant::now();
        let known = self.previous.len();
        self.previous.resize(memory.len(), 0);
        for (old, new) in self.previous.chunks_mut(state::PAGE).zip(memory.chunks(state::PAGE)) {
            if old != new {
                old.copy_from_slice(new);
                self.changed += usize::from(known > 0);
            }
        }
        self.time += started.elapsed();
        self.frames += 1;
    }
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let script = match &args.inputs {
        Some(path) => InputScript::parse(&fs::read_to_string(path)?)?,
        None => InputScript::default(),
    };
    let mut machine = Machine::start(&fs::read(&args.cart)?)?;
    if let Some(path) = &args.load {
        machine.load(&fs::read(path)?)?;
    }
    let first = machine.console().frame() as u32;
    let mut hashes = Vec::new();
    let mut slowest = Duration::ZERO;
    let mut rewind = None;
    let mut history = args.history.then(History::default);
    let started = Instant::now();
    for frame in first..args.frames {
        if args.save_at == Some(frame) {
            let path = args.save.as_ref().ok_or("--save-at needs --save FILE")?;
            fs::write(path, machine.save())?;
        }
        if args.rewind_to == Some(frame) {
            let begin = Instant::now();
            let file = machine.save();
            eprintln!("saved frame {frame}: {} bytes in {:?}", file.len(), begin.elapsed());
            rewind = Some((file, hashes.len()));
        }
        let begin = Instant::now();
        machine.frame(&script)?;
        slowest = slowest.max(begin.elapsed());
        hashes.push(machine.console().frame_hash());
        if let Some(history) = &mut history {
            history.record(machine.live.memory.data(&machine.live.store));
        }
    }
    eprintln!("{} frames in {:?}, slowest update {slowest:?}", hashes.len(), started.elapsed());
    if let Some(history) = &history {
        let kilobytes = (history.changed * state::PAGE) as f64 / 1024.0 / f64::from(history.frames);
        eprintln!(
            "history: {kilobytes:.1} KB per frame, {:?} per frame, {} KB of memory",
            history.time / history.frames, history.previous.len() / 1024
        );
    }
    if let Some((file, position)) = rewind {
        let begin = Instant::now();
        machine.load(&file)?;
        eprintln!("restored in {:?}", begin.elapsed());
        for expected in &hashes[position..] {
            let frame = machine.console().frame();
            machine.frame(&script)?;
            if machine.console().frame_hash() != *expected {
                return Err(format!("the replay differs at frame {frame}").into());
            }
        }
        eprintln!("replayed {} identical frames", hashes.len() - position);
    }
    if let Some(path) = &args.hashes {
        fs::write(path, hashes.iter().map(|h| format!("{h:016x}\n")).collect::<String>())?;
    }
    if let Some(path) = &args.png {
        let mut rgba = vec![0; WIDTH * HEIGHT * 4];
        machine.console().write_rgba(&mut rgba);
        let mut encoder = png::Encoder::new(fs::File::create(path)?, WIDTH as u32, HEIGHT as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.write_header()?.write_image_data(&rgba)?;
    }
    Ok(())
}

fn main() {
    let result = parse_args().map_err(Into::into).and_then(|args| run(&args));
    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
