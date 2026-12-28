//! Headless host: runs a cartridge without a window and reports frame hashes.
//!
//! headless CART.wasm [--frames N] [--inputs FILE] [--hashes FILE] [--png FILE]

use console_core::{Console, HEIGHT, InputScript, MAX_TRANSFER, WIDTH};
use std::{error::Error, fs, time::{Duration, Instant}};
use wasmtime::{Caller, Config, Engine, Extern, Linker, Module, Store, Trap};

const TICK: Duration = Duration::from_millis(50);
/// A single call into the cartridge may last about two seconds.
const CALL_BUDGET: u64 = 40;

struct Args {
    cart: String,
    frames: u32,
    inputs: Option<String>,
    hashes: Option<String>,
    png: Option<String>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args { cart: String::new(), frames: 600, inputs: None, hashes: None, png: None };
    let mut list = std::env::args().skip(1);
    while let Some(arg) = list.next() {
        let mut value = || list.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--frames" => args.frames = value()?.parse().map_err(|_| "--frames needs a number")?,
            "--inputs" => args.inputs = Some(value()?),
            "--hashes" => args.hashes = Some(value()?),
            "--png" => args.png = Some(value()?),
            _ if arg.starts_with("--") => return Err(format!("unknown option {arg}")),
            _ => args.cart = arg,
        }
    }
    if args.cart.is_empty() { Err("missing cartridge path".into()) } else { Ok(args) }
}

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

fn abi(engine: &Engine) -> wasmtime::Result<Linker<Console>> {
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
    l.func_wrap(M, "load_sprite", |mut c: C, id: i32, w: i32, h: i32, ptr: i32, len: i32| {
        let pixels = block(&mut c, ptr, len)?;
        wasmtime::Result::Ok(i32::from(c.data_mut().load_sprite(id, w, h, &pixels)))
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
    Ok(l)
}

fn describe(error: wasmtime::Error, place: &str) -> String {
    match error.downcast_ref::<Trap>() {
        Some(Trap::Interrupt) => format!("timeout: the cartridge did not return from {place}"),
        _ => format!("cartridge error in {place}: {error:#}"),
    }
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let script = match &args.inputs {
        Some(path) => InputScript::parse(&fs::read_to_string(path)?)?,
        None => InputScript::default(),
    };
    let mut config = Config::new();
    config.epoch_interruption(true);
    let engine = Engine::new(&config)?;
    let ticker = engine.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(TICK);
        ticker.increment_epoch();
    });

    let module = Module::new(&engine, fs::read(&args.cart)?)?;
    let mut store = Store::new(&engine, Console::new());
    store.set_epoch_deadline(CALL_BUDGET);
    let instance = abi(&engine)?.instantiate(&mut store, &module).map_err(|e| describe(e, "loading"))?;
    let init = instance.get_typed_func::<(), ()>(&mut store, "init")?;
    let update = instance.get_typed_func::<(), ()>(&mut store, "update")?;

    init.call(&mut store, ()).map_err(|e| describe(e, "init"))?;
    let mut hashes = String::new();
    let mut slowest = Duration::ZERO;
    let started = Instant::now();
    for frame in 0..args.frames {
        store.data_mut().begin_frame(script.buttons(frame));
        store.set_epoch_deadline(CALL_BUDGET);
        let call = Instant::now();
        let result = update.call(&mut store, ());
        slowest = slowest.max(call.elapsed());
        eprint!("{}", store.data_mut().take_log());
        result.map_err(|e| describe(e, &format!("update, frame {frame}")))?;
        store.data_mut().end_frame();
        hashes.push_str(&format!("{:016x}\n", store.data().frame_hash()));
    }
    eprintln!("{} frames in {:?}, slowest update {slowest:?}", args.frames, started.elapsed());
    if let Some(path) = &args.hashes {
        fs::write(path, hashes)?;
    }
    if let Some(path) = &args.png {
        let mut rgba = vec![0; WIDTH * HEIGHT * 4];
        store.data().write_rgba(&mut rgba);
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
