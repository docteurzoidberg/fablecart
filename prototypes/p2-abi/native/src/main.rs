//! Headless host: runs a cartridge without a window and reports frame hashes.
//!
//! headless CART.wasm [--frames N] [--inputs FILE] [--hashes FILE] [--picture-hashes FILE] [--png FILE]
//!          [--save-at N --save FILE] [--load FILE] [--rewind-to N] [--history]
//!          [--wav FILE] [--sound-report FILE] [--json FILE] [--log FILE] [--shots LIST --shots-dir DIR]
//!          [--start-save FILE] [--end-save FILE] [--points FILE] [--times FILE] [--uncounted]
//!
//! --frames is the number of the last frame, also after --load.
//! --hashes covers the screen, the palette and the sound. --picture-hashes only covers what the player sees: two games
//! that number their colors in another way can have the same ones.
//! --rewind-to saves at frame N, plays to the end, goes back and checks the replay.
//! --wav writes the sound, --sound-report tells what was played and what went wrong.
//! --shots writes one PNG per frame of the list, such as 60,120,200-260/20, and a sheet with all of them.
//! --json writes everything an agent wants to know about the run, even when the cartridge fails.
//! --start-save gives the game what it kept for its player, --end-save writes what it keeps at the end.
//! --log writes every message of the game, one per line, with its frame.
//! --points writes the work of each frame, in points: it is the same on every machine.
//! --times writes how long each frame took, in microseconds.
//! --uncounted does not count it, to measure what counting costs.
//! --history measures what keeping every frame in memory would cost.

mod run_report;
mod sound_report;

use console_core::{ABI, Console, FULL_LOAD, HEIGHT, KINDS, InputScript, MAX_SOUND_FILE, MAX_TRANSFER, POINTS, STATE_GLOBAL, WIDTH, Work, picture_files, prepare, resources, sprites_text::Files, state::{self, ModuleState}};
use run_report::{RunReport, frame_list};
use sound_report::SoundReport;
use std::{error::Error, fmt, fs, sync::Arc, time::{Duration, Instant}};
use wasmtime::{Caller, Config, Engine, Extern, Func, Global, Instance, Linker, Memory, Module, Store, Trap, TypedFunc, Val, ValType};

const TICK: Duration = Duration::from_millis(50);
/// A single call into the cartridge may last about two seconds.
const CALL_BUDGET: u64 = 40;

struct Args {
    cart: String,
    frames: u32,
    inputs: Option<String>,
    hashes: Option<String>,
    picture_hashes: Option<String>,
    png: Option<String>,
    save: Option<String>,
    save_at: Option<u32>,
    load: Option<String>,
    rewind_to: Option<u32>,
    history: bool,
    wav: Option<String>,
    sound_report: Option<String>,
    json: Option<String>,
    log: Option<String>,
    shots: Vec<u32>,
    shots_dir: String,
    start_save: Option<String>,
    end_save: Option<String>,
    points: Option<String>,
    times: Option<String>,
    counted: bool,
}

fn number(option: &str, value: String) -> Result<u32, String> {
    value.parse().map_err(|_| format!("{option} needs a number"))
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        cart: String::new(), frames: 600, inputs: None, hashes: None, picture_hashes: None, png: None,
        save: None, save_at: None, load: None, rewind_to: None, history: false, wav: None, sound_report: None,
        json: None, log: None, shots: Vec::new(), shots_dir: ".".into(), start_save: None, end_save: None,
        points: None, times: None, counted: true,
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
            "--points" => args.points = Some(value()?),
            "--times" => args.times = Some(value()?),
            "--uncounted" => args.counted = false,
            "--inputs" => args.inputs = Some(value()?),
            "--hashes" => args.hashes = Some(value()?),
            "--picture-hashes" => args.picture_hashes = Some(value()?),
            "--json" => args.json = Some(value()?),
            "--log" => args.log = Some(value()?),
            "--shots" => args.shots = frame_list(&value()?)?,
            "--shots-dir" => args.shots_dir = value()?,
            "--start-save" => args.start_save = Some(value()?),
            "--end-save" => args.end_save = Some(value()?),
            "--wav" => args.wav = Some(value()?),
            "--sound-report" => args.sound_report = Some(value()?),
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

/// What the cartridge and its libraries can reach.
#[derive(Default)]
struct Host {
    console: Console,
    /// Functions of the libraries, for scripts: they cannot import them.
    functions: Vec<Func>,
}

/// Same conversion as JavaScript: fractions are cut, and large values wrap around.
fn to_i32(value: f64) -> i32 {
    if value.is_finite() { value.trunc().rem_euclid(4294967296.0) as u32 as i32 } else { 0 }
}

/// Calls a library function with numbers stored as `f64`.
fn library_call(c: &mut Caller<'_, Host>, function: i32, args: &[u8]) -> wasmtime::Result<f64> {
    let error = |text: String| wasmtime::Error::msg(text);
    let function = *c.data().functions.get(function as usize).ok_or_else(|| error("unknown library function".into()))?;
    let ty = function.ty(&*c);
    let args = args.as_chunks::<8>().0;
    if ty.params().len() != args.len() {
        return Err(error(format!("a library function needs {} arguments, got {}", ty.params().len(), args.len())));
    }
    let args: Vec<Val> = ty
        .params()
        .zip(args)
        .map(|(ty, bytes)| {
            let value = f64::from_le_bytes(*bytes);
            match ty {
                ValType::I32 => Ok(Val::I32(to_i32(value))),
                ValType::F32 => Ok(Val::F32((value as f32).to_bits())),
                ValType::F64 => Ok(Val::F64(value.to_bits())),
                _ => Err(error("library functions only take numbers".into())),
            }
        })
        .collect::<Result<_, _>>()?;
    let mut results = vec![Val::I32(0); ty.results().len()];
    function.call(c, &args, &mut results)?;
    match results.first() {
        None => Ok(0.0),
        Some(Val::I32(v)) => Ok(f64::from(*v)),
        Some(Val::F32(bits)) => Ok(f64::from(f32::from_bits(*bits))),
        Some(Val::F64(bits)) => Ok(f64::from_bits(*bits)),
        Some(_) => Err(error("library functions only return numbers".into())),
    }
}

/// Copies a block out of cartridge memory. Out of bounds or oversized blocks stop the cartridge.
fn block(caller: &mut Caller<'_, Host>, ptr: i32, len: i32) -> wasmtime::Result<Vec<u8>> {
    block_up_to(MAX_TRANSFER, caller, ptr, len)
}

fn block_up_to(limit: usize, caller: &mut Caller<'_, Host>, ptr: i32, len: i32) -> wasmtime::Result<Vec<u8>> {
    let Some(Extern::Memory(memory)) = caller.get_export("memory") else {
        return Err(wasmtime::Error::msg("the cartridge does not export its memory"));
    };
    let (ptr, len) = (ptr as u32 as usize, len as u32 as usize);
    if len > limit {
        return Err(wasmtime::Error::msg(format!("block of {len} bytes, the limit is {limit}")));
    }
    let bytes = memory.data(&caller).get(ptr..ptr + len);
    Ok(bytes.ok_or_else(|| wasmtime::Error::msg("block outside of cartridge memory"))?.to_vec())
}

/// Copies as much as fits in a block of cartridge memory. Returns the number of bytes.
fn give(caller: &mut Caller<'_, Host>, bytes: &[u8], ptr: i32, len: i32) -> wasmtime::Result<i32> {
    let Some(Extern::Memory(memory)) = caller.get_export("memory") else {
        return Err(wasmtime::Error::msg("the cartridge does not export its memory"));
    };
    let count = bytes.len().min(len as u32 as usize);
    memory.write(caller, ptr as u32 as usize, &bytes[..count])?;
    Ok(count as i32)
}

fn abi(engine: &Engine, files: Files, library_functions: Vec<String>) -> wasmtime::Result<Linker<Host>> {
    type C<'a> = Caller<'a, Host>;
    const M: &str = ABI;
    let mut l = Linker::new(engine);
    l.func_wrap(M, "clear", |mut c: C, color: i32| c.data_mut().console.clear(color))?;
    l.func_wrap(M, "set_color", |mut c: C, index: i32, rgb: i32| c.data_mut().console.set_color(index, rgb))?;
    l.func_wrap(M, "rect", |mut c: C, x: i32, y: i32, w: i32, h: i32, color: i32| c.data_mut().console.rect(x, y, w, h, color))?;
    l.func_wrap(M, "sprite", |mut c: C, id: i32, x: i32, y: i32, flags: i32| c.data_mut().console.sprite(id, x, y, flags))?;
    l.func_wrap(M, "button", |mut c: C, button: i32| c.data_mut().console.button(button))?;
    l.func_wrap(M, "button_pressed", |mut c: C, button: i32| c.data_mut().console.button_pressed(button))?;
    l.func_wrap(M, "mouse", |mut c: C, part: i32| c.data_mut().console.mouse(part))?;
    l.func_wrap(M, "capture_mouse", |mut c: C, on: i32| c.data_mut().console.capture_mouse(on))?;
    l.func_wrap(M, "show_cursor", |mut c: C, shown: i32| c.data_mut().console.show_cursor(shown))?;
    l.func_wrap(M, "cursor", |mut c: C, name: i32, name_len: i32, origin: i32, origin_x: i32, origin_y: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.cursor(&name, origin, origin_x, origin_y))
    })?;
    l.func_wrap(M, "frame", |c: C| c.data().console.frame())?;
    l.func_wrap(M, "random", |mut c: C| c.data_mut().console.random())?;
    l.func_wrap(M, "sprite_ex", |mut c: C, image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32| c.data_mut().console.sprite_ex(image, x, y, flags, priority, angle, zoom))?;
    l.func_wrap(M, "draw_to", |mut c: C, plane: i32| c.data_mut().console.draw_to(plane))?;
    l.func_wrap(M, "plane_off", |mut c: C, plane: i32| c.data_mut().console.plane_off(plane))?;
    l.func_wrap(M, "plane_bitmap", |mut c: C, plane: i32| c.data_mut().console.plane_bitmap(plane))?;
    l.func_wrap(M, "plane_tiles", |mut c: C, plane: i32, columns: i32, rows: i32, size: i32| c.data_mut().console.plane_tiles(plane, columns, rows, size))?;
    l.func_wrap(M, "set_tile", |mut c: C, plane: i32, column: i32, row: i32, image: i32, flags: i32| c.data_mut().console.set_tile(plane, column, row, image, flags))?;
    l.func_wrap(M, "tile", |mut c: C, plane: i32, column: i32, row: i32| c.data_mut().console.tile(plane, column, row))?;
    l.func_wrap(M, "scroll", |mut c: C, plane: i32, x: i32, y: i32| c.data_mut().console.scroll(plane, x, y))?;
    l.func_wrap(M, "scroll_line", |mut c: C, plane: i32, line: i32, offset: i32| c.data_mut().console.scroll_line(plane, line, offset))?;
    l.func_wrap(M, "transform", |mut c: C, plane: i32, x: f32, y: f32, angle: f32, zoom: f32| c.data_mut().console.transform(plane, x, y, angle, zoom))?;
    l.func_wrap(M, "floor", |mut c: C, plane: i32, x: f32, y: f32, angle: f32, height: f32, horizon: i32| c.data_mut().console.floor(plane, x, y, angle, height, horizon))?;
    l.func_wrap(M, "set_map", |mut c: C, plane: i32, ptr: i32, len: i32| {
        let cells = block(&mut c, ptr, len)?;
        wasmtime::Result::Ok(i32::from(c.data_mut().console.set_map(plane, &cells)))
    })?;
    l.func_wrap(M, "load_image", |mut c: C, id: i32, w: i32, h: i32, ptr: i32, len: i32| {
        let pixels = block(&mut c, ptr, len)?;
        wasmtime::Result::Ok(i32::from(c.data_mut().console.load_image(id, w, h, &pixels)))
    })?;
    l.func_wrap(M, "text", |mut c: C, ptr: i32, len: i32, x: i32, y: i32, color: i32| {
        let bytes = block(&mut c, ptr, len)?;
        c.data_mut().console.text(&bytes, x, y, color);
        wasmtime::Result::Ok(())
    })?;
    l.func_wrap(M, "text_full", |mut c: C, ptr: i32, len: i32, x: i32, y: i32, color: i32, font: i32, zoom: i32, colors: i32| {
        let bytes = block(&mut c, ptr, len)?;
        c.data_mut().console.text_full(&bytes, x, y, color, font, zoom, colors);
        wasmtime::Result::Ok(())
    })?;
    l.func_wrap(M, "load_sprites", |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.load_sprites(&name))
    })?;
    l.func_wrap(M, "unload_sprites", |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.unload_sprites(&name))
    })?;
    l.func_wrap(M, "sheet_image", |mut c: C, name: i32, name_len: i32, index: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.sheet_image(&name, index))
    })?;
    l.func_wrap(M, "animation_image", |mut c: C, name: i32, name_len: i32, since: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.animation_image(&name, since))
    })?;
    l.func_wrap(M, "color_list", |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.color_list(&name))
    })?;
    l.func_wrap(M, "font", |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.font(&name))
    })?;
    l.func_wrap(M, "use_palette", |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.use_palette(&name))
    })?;
    l.func_wrap(M, "mix_palettes", |mut c: C, from: i32, from_len: i32, to: i32, to_len: i32, part: f32| {
        let (from, to) = (block(&mut c, from, from_len)?, block(&mut c, to, to_len)?);
        wasmtime::Result::Ok(c.data_mut().console.mix_palettes(&from, &to, part))
    })?;
    l.func_wrap(M, "color", |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.color(&name))
    })?;
    l.func_wrap(M, "model", |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.model(&name))
    })?;
    l.func_wrap(M, "materials", |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.materials(&name))
    })?;
    l.func_wrap(M, "model_size", |c: C, model: i32| c.data().console.model_size(model))?;
    l.func_wrap(M, "texture", |c: C, index: i32, part: i32| c.data().console.texture(index, part))?;
    l.func_wrap(M, "read_model", |mut c: C, model: i32, materials: i32, ptr: i32, len: i32| {
        let Some(cubes) = c.data_mut().console.read_model(model, materials) else { return wasmtime::Result::Ok(-1) };
        give(&mut c, &cubes, ptr, len)
    })?;
    l.func_wrap(M, "show_map", |mut c: C, plane: i32, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.show_map(plane, &name))
    })?;
    l.func_wrap(M, "map_cells", |mut c: C, name: i32, name_len: i32, letter: i32, ptr: i32, len: i32| {
        let name = block(&mut c, name, name_len)?;
        let Some(cells) = c.data_mut().console.map_cells(&name, letter) else { return wasmtime::Result::Ok(-1) };
        give(&mut c, &cells, ptr, len)?;
        wasmtime::Result::Ok((cells.len() / 2) as i32)
    })?;
    l.func_wrap(M, "plane_colors", |mut c: C, plane: i32, colors: i32| c.data_mut().console.plane_colors(plane, colors))?;
    l.func_wrap(M, "sprite_full", |mut c: C, image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32, origin: i32, origin_x: i32, origin_y: i32, colors: i32| c.data_mut().console.sprite_full(image, x, y, flags, priority, angle, zoom, origin, origin_x, origin_y, colors))?;
    l.func_wrap(M, "save", |mut c: C, ptr: i32, len: i32| {
        let bytes = block(&mut c, ptr, len)?;
        wasmtime::Result::Ok(c.data_mut().console.save(&bytes))
    })?;
    l.func_wrap(M, "load", |mut c: C, ptr: i32, len: i32| {
        let Some(save) = c.data().console.saved().map(<[u8]>::to_vec) else { return wasmtime::Result::Ok(-1) };
        give(&mut c, &save, ptr, len)?;
        wasmtime::Result::Ok(save.len() as i32)
    })?;
    l.func_wrap(M, "log", |mut c: C, ptr: i32, len: i32| {
        let bytes = block(&mut c, ptr, len)?;
        c.data_mut().console.log(&bytes);
        wasmtime::Result::Ok(())
    })?;
    l.func_wrap(M, "watch", |mut c: C, name: i32, name_len: i32, value: f64| {
        let name = block(&mut c, name, name_len)?;
        c.data_mut().console.watch(&name, value);
        wasmtime::Result::Ok(())
    })?;
    l.func_wrap(M, "fail", |mut c: C, ptr: i32, len: i32| -> wasmtime::Result<()> {
        let message = String::from_utf8_lossy(&block(&mut c, ptr, len)?).into_owned();
        Err(CartridgeFailure(message).into())
    })?;
    l.func_wrap(M, "image_size", |c: C, image: i32| c.data().console.image_size(image))?;
    l.func_wrap(M, "draw_pixels", |mut c: C, x: i32, y: i32, w: i32, h: i32, ptr: i32, len: i32| {
        let pixels = block(&mut c, ptr, len)?;
        wasmtime::Result::Ok(i32::from(c.data_mut().console.draw_pixels(x, y, w, h, &pixels)))
    })?;
    l.func_wrap(M, "read_image", |mut c: C, image: i32, ptr: i32, len: i32| {
        let Some(pixels) = c.data_mut().console.image_pixels(image).map(<[u8]>::to_vec) else { return wasmtime::Result::Ok(-1) };
        give(&mut c, &pixels, ptr, len)
    })?;
    l.func_wrap(M, "load_sounds", |mut c: C, ptr: i32, len: i32| {
        let text = block(&mut c, ptr, len)?;
        wasmtime::Result::Ok(c.data_mut().console.load_sounds(&text))
    })?;
    l.func_wrap(M, "load_wav", |mut c: C, sample: i32, ptr: i32, len: i32| {
        let file = block_up_to(MAX_SOUND_FILE, &mut c, ptr, len)?;
        wasmtime::Result::Ok(c.data_mut().console.load_wav(sample, &file))
    })?;
    l.func_wrap(M, "load_sample", |mut c: C, sample: i32, rate: i32, ptr: i32, len: i32| {
        let data = block_up_to(MAX_SOUND_FILE, &mut c, ptr, len)?;
        wasmtime::Result::Ok(c.data_mut().console.load_sample(sample, rate, &data))
    })?;
    l.func_wrap(M, "play_sound", |mut c: C, name: i32, name_len: i32, note: f32, volume: i32, pan: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.play_sound(&name, note, volume, pan))
    })?;
    l.func_wrap(M, "tune_sound", |mut c: C, sound: i32, note: f32, volume: i32, pan: i32| c.data_mut().console.tune_sound(sound, note, volume, pan))?;
    l.func_wrap(M, "stop_sound", |mut c: C, sound: i32| c.data_mut().console.stop_sound(sound))?;
    l.func_wrap(M, "play_music", |mut c: C, name: i32, name_len: i32, looped: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(c.data_mut().console.play_music(&name, looped))
    })?;
    l.func_wrap(M, "stop_music", |mut c: C| c.data_mut().console.stop_music())?;
    l.func_wrap(M, "last_error", |mut c: C, ptr: i32, len: i32| {
        let message = c.data().console.last_error.clone();
        give(&mut c, message.as_bytes(), ptr, len)
    })?;
    l.func_wrap(M, "library_function", move |mut c: C, name: i32, name_len: i32| {
        let name = block(&mut c, name, name_len)?;
        wasmtime::Result::Ok(library_functions.iter().position(|f| f.as_bytes() == name).map_or(-1, |i| i as i32))
    })?;
    l.func_wrap(M, "library_call", |mut c: C, function: i32, args: i32, count: i32| {
        let args = block(&mut c, args, count.saturating_mul(8))?;
        library_call(&mut c, function, &args)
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
        give(&mut c, file, ptr, len)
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
    linker: Linker<Host>,
    /// The libraries, then the cartridge.
    modules: Vec<LoadedModule>,
    cart_id: u64,
    /// Files that the console reads by itself.
    files: Arc<Files>,
    live: Live,
    /// What the game wrote, with the frame.
    messages: Vec<(u32, String)>,
}

struct LoadedModule {
    name: String,
    module: Module,
    global_count: usize,
}

impl LoadedModule {
    /// Functions that a script can call, in the order of the module.
    fn functions(&self) -> impl Iterator<Item = &str> {
        self.module.exports().filter(|e| e.ty().func().is_some()).map(|e| e.name())
    }

    /// What a save state must hold: the memory and the mutable globals.
    fn saved_parts(&self, store: &mut Store<Host>, instance: &Instance) -> wasmtime::Result<(Memory, Vec<Global>)> {
        let memory = instance
            .get_memory(&mut *store, "memory")
            .ok_or_else(|| wasmtime::Error::msg("the cartridge or a library does not export its memory"))?;
        let globals = (0..self.global_count)
            .map(|i| instance.get_global(&mut *store, &format!("{STATE_GLOBAL}{i}")).expect("added by prepare"))
            .collect();
        Ok((memory, globals))
    }
}

struct Live {
    store: Store<Host>,
    init: TypedFunc<(), ()>,
    update: TypedFunc<(), ()>,
    /// Memory and mutable globals of each module.
    parts: Vec<(Memory, Vec<Global>)>,
    /// Where each module counts its work.
    points: Vec<Global>,
}

/// Work of one frame, in points.
#[derive(Default)]
struct Spent {
    /// Of the code of each library, then of the game. Empty when it is not counted.
    code: Vec<u64>,
    console: Work,
}

impl Spent {
    fn total(&self) -> u64 {
        self.code.iter().sum::<u64>() + self.console.total()
    }
}

impl Live {
    fn new(linker: &Linker<Host>, modules: &[LoadedModule]) -> wasmtime::Result<Self> {
        let mut store = Store::new(linker.engine(), Host::default());
        store.set_epoch_deadline(CALL_BUDGET);
        let mut linker = linker.clone();
        let mut parts = Vec::new();
        let mut points = Vec::new();
        let (cart, libraries) = modules.split_last().expect("prepare returns the cartridge");
        // Libraries only see the console: they are linked for the cartridge once all are ready.
        let mut instances = Vec::new();
        for library in libraries {
            let instance = linker.instantiate(&mut store, &library.module)?;
            parts.push(library.saved_parts(&mut store, &instance)?);
            points.extend(instance.get_global(&mut store, POINTS));
            for name in library.functions() {
                let function = instance.get_func(&mut store, name).expect("listed by the module");
                store.data_mut().functions.push(function);
            }
            instances.push((&library.name, instance));
        }
        for (name, instance) in instances {
            linker.instance(&mut store, name, instance)?;
        }
        let instance = linker.instantiate(&mut store, &cart.module)?;
        parts.push(cart.saved_parts(&mut store, &instance)?);
        points.extend(instance.get_global(&mut store, POINTS));
        let init = instance.get_typed_func(&mut store, "init")?;
        let update = instance.get_typed_func(&mut store, "update")?;
        Ok(Self { store, init, update, parts, points })
    }

    /// Work of the game, of its libraries and of the console for them since the last call.
    fn take_points(&mut self) -> Spent {
        let code = self.points.iter().map(|global| {
            let points = global_bits(global.get(&mut self.store));
            global.set(&mut self.store, Val::I64(0)).expect("a mutable number");
            points
        });
        let code = code.collect();
        Spent { code, console: self.store.data_mut().console.take_work() }
    }
}

impl Machine {
    /// Loads the cartridge. `init` comes next.
    fn new(cart: &[u8], counted: bool) -> Result<Self, Box<dyn Error>> {
        let mut config = Config::new();
        config.epoch_interruption(true);
        let engine = Engine::new(&config)?;
        let ticker = engine.clone();
        let modules = prepare(cart, counted)?
            .into_iter()
            .map(|m| Ok(LoadedModule { name: m.name, module: Module::new(&engine, m.wasm)?, global_count: m.globals.len() }))
            .collect::<wasmtime::Result<Vec<_>>>()?;
        std::thread::spawn(move || loop {
            std::thread::sleep(TICK);
            ticker.increment_epoch();
        });
        let libraries = &modules[..modules.len() - 1];
        let functions = libraries.iter().flat_map(|l| l.functions().map(|f| format!("{}.{f}", l.name))).collect();
        let linker = abi(&engine, resources(cart), functions)?;
        let mut live = Live::new(&linker, &modules).map_err(|e| describe(e, "loading"))?;
        let files = picture_files(cart);
        live.store.data_mut().console.insert_cartridge(files.clone());
        observe(&mut live);
        Ok(Self { linker, modules, cart_id: state::cart_id(cart), files, live, messages: Vec::new() })
    }

    fn init(&mut self) -> Result<(), String> {
        let result = self.live.init.clone().call(&mut self.live.store, ());
        self.keep_log(0);
        result.map_err(|e| describe(e, "init"))
    }

    fn keep_log(&mut self, frame: u32) {
        let log = self.live.store.data_mut().console.take_log();
        eprint!("{log}");
        self.messages.extend(log.lines().map(|line| (frame, line.to_owned())));
    }

    fn console(&self) -> &Console {
        &self.live.store.data().console
    }

    fn frame(&mut self, script: &InputScript) -> Result<(), String> {
        let Live { store, update, .. } = &mut self.live;
        let frame = store.data().console.frame() as u32;
        store.data_mut().console.insert_mouse(script.mouse(frame));
        store.data_mut().console.begin_frame(script.buttons(frame));
        store.set_epoch_deadline(CALL_BUDGET);
        let result = update.call(&mut *store, ());
        if result.is_ok() {
            store.data_mut().console.end_frame();
        }
        self.keep_log(frame);
        result.map_err(|e| describe(e, &format!("update, frame {frame}")))
    }

    fn save(&mut self) -> Vec<u8> {
        let Live { store, parts, .. } = &mut self.live;
        let modules: Vec<ModuleState> = parts
            .iter()
            .map(|(memory, globals)| ModuleState {
                globals: globals.iter().map(|global| global_bits(global.get(&mut *store))).collect(),
                memory: memory.data(&*store).to_vec(),
            })
            .collect();
        state::encode(self.cart_id, &store.data().console, &modules)
    }

    /// Memory can only grow, so the state goes into fresh instances.
    fn load(&mut self, file: &[u8]) -> Result<(), Box<dyn Error>> {
        let state = state::decode(self.cart_id, file, &self.files)?;
        let mut live = Live::new(&self.linker, &self.modules)?;
        let shape = state.modules.iter().map(|m| m.globals.len());
        if !shape.eq(self.modules.iter().map(|m| m.global_count)) {
            return Err("this save state is damaged".into());
        }
        for ((memory, globals), saved) in live.parts.iter().zip(state.modules) {
            let missing = saved.memory.len().saturating_sub(memory.data_size(&live.store));
            memory.grow(&mut live.store, (missing / 65536) as u64)?;
            memory.write(&mut live.store, 0, &saved.memory)?;
            for (global, bits) in globals.iter().zip(saved.globals) {
                let value = match global.ty(&live.store).content() {
                    ValType::I32 => Val::I32(bits as u32 as i32),
                    ValType::I64 => Val::I64(bits as i64),
                    ValType::F32 => Val::F32(bits as u32),
                    _ => Val::F64(bits),
                };
                global.set(&mut live.store, value)?;
            }
        }
        // Last: loading the instances may have called the console.
        live.store.data_mut().console = state.console;
        observe(&mut live);
        self.live = live;
        Ok(())
    }
}

/// Asks the console for what the reports need. A restored console forgot it.
fn observe(live: &mut Live) {
    let console = &mut live.store.data_mut().console;
    console.sound.events = Some(Vec::new());
    console.watched = Some(Vec::new());
}

fn global_bits(value: Val) -> u64 {
    match value {
        Val::I32(v) => u64::from(v as u32),
        Val::I64(v) => v as u64,
        Val::F32(bits) => u64::from(bits),
        Val::F64(bits) => bits,
        _ => unreachable!("refused by prepare"),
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
    let mut report = RunReport::new(&args.shots, &args.shots_dir);
    let mut machine = Machine::new(&fs::read(&args.cart)?, args.counted)?;
    report.modules = machine.modules.iter().map(|m| if m.name.is_empty() { "code of the game".into() } else { format!("library {}", m.name) }).collect();
    let save = args.start_save.as_ref().map(|path| fs::read(path).map_err(|e| format!("{path}: {e}"))).transpose()?;
    if let Some(save) = save.as_ref().or(script.save.as_ref()) {
        machine.live.store.data_mut().console.insert_save(save);
    }
    let result = play(args, &script, &mut machine, &mut report);
    if let Some(path) = &args.log {
        fs::write(path, machine.messages.iter().map(|(frame, text)| format!("frame {frame}: {text}\n")).collect::<String>())?;
    }
    if let Some(path) = &args.json {
        let error = result.as_ref().err().map(|e| e.to_string());
        fs::write(path, report.json(&machine.messages, error, machine.console().saved())?)?;
    }
    if let (Some(path), Some(save)) = (&args.end_save, machine.console().saved()) {
        fs::write(path, save)?;
    }
    result
}

fn play(args: &Args, script: &InputScript, machine: &mut Machine, report: &mut RunReport) -> Result<(), Box<dyn Error>> {
    machine.init()?;
    if let Some(path) = &args.load {
        machine.load(&fs::read(path)?)?;
    }
    let first = machine.console().frame() as u32;
    let mut hashes = Vec::new();
    let mut points = Vec::new();
    let mut times = Vec::new();
    machine.live.take_points();
    let mut pictures = Vec::new();
    let mut slowest = Duration::ZERO;
    let mut rewind = None;
    report.sound = SoundReport::new(first);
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
        machine.frame(script)?;
        let spent = begin.elapsed();
        slowest = slowest.max(spent);
        let work = machine.live.take_points();
        points.push(work.total());
        times.push(spent);
        report.record_work(frame, &work);
        report.record(frame, spent, &mut machine.live.store.data_mut().console)?;
        hashes.push(machine.console().frame_hash());
        if args.picture_hashes.is_some() {
            pictures.push(console_core::fnv(run_report::picture(machine.console()).into_iter()));
        }
        if let Some(history) = &mut history {
            let memories: Vec<_> = machine.live.parts.iter().map(|(m, _)| m.data(&machine.live.store)).collect();
            history.record(&memories.concat());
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
            machine.frame(script)?;
            if machine.console().frame_hash() != *expected {
                return Err(format!("the replay differs at frame {frame}").into());
            }
        }
        eprintln!("replayed {} identical frames", hashes.len() - position);
    }
    if let Some(path) = &args.points {
        fs::write(path, points.iter().map(|p| format!("{p}\n")).collect::<String>())?;
    }
    if let Some(path) = &args.times {
        fs::write(path, times.iter().map(|t| format!("{:.1}\n", t.as_secs_f64() * 1e6)).collect::<String>())?;
    }
    if let Some(path) = &args.wav {
        fs::write(path, report.sound.wav())?;
    }
    if let Some(path) = &args.sound_report {
        fs::write(path, report.sound.text())?;
    }
    for (path, list) in [(&args.hashes, &hashes), (&args.picture_hashes, &pictures)] {
        if let Some(path) = path {
            fs::write(path, list.iter().map(|h| format!("{h:016x}\n")).collect::<String>())?;
        }
    }
    if let Some(path) = &args.png {
        run_report::write_png(path.as_ref(), &run_report::picture(machine.console()), WIDTH, HEIGHT)?;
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
