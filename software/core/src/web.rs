//! WebAssembly exports of the core. Functions that take only numbers are
//! imported by the cartridge directly. Block transfers go through `transfer`:
//! the page copies cartridge memory there, then calls the matching function.

use crate::{Console, InputScript, MAX_TRANSFER, MORE_TO_START, MouseInput, PIXELS, Prepared, picture_files, player, prepare, sprites_text::Files, state::{self, ModuleState, Reader}};
use std::{alloc::{GlobalAlloc, Layout, System}, cell::RefCell, sync::{Arc, atomic::{AtomicBool, Ordering::Relaxed}}};

/// The usual memory, which remembers that it was full: the program stops right after, without saying why.
struct Remembering;

static FULL: AtomicBool = AtomicBool::new(false);

#[global_allocator]
static MEMORY: Remembering = Remembering;

fn seen(place: *mut u8) -> *mut u8 {
    if place.is_null() {
        FULL.store(true, Relaxed);
    }
    place
}

// SAFETY: everything is done by the usual memory.
unsafe impl GlobalAlloc for Remembering {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        seen(unsafe { System.alloc(layout) })
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        seen(unsafe { System.alloc_zeroed(layout) })
    }

    unsafe fn realloc(&self, place: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        seen(unsafe { System.realloc(place, layout, size) })
    }

    unsafe fn dealloc(&self, place: *mut u8, layout: Layout) {
        unsafe { System.dealloc(place, layout) }
    }
}

/// Whether the core stopped because it had no memory left. Nothing else can be asked from it then.
#[unsafe(no_mangle)]
pub extern "C" fn memory_full() -> i32 {
    i32::from(FULL.load(Relaxed))
}

struct Host {
    console: Console,
    transfer: Vec<u8>,
    rgba: Vec<u8>,
    script: InputScript,
    /// Large blocks exchanged with the page: cartridges and save states.
    buffer: Vec<u8>,
    cart_id: u64,
    /// Files of the cartridge that the console reads by itself.
    files: Arc<Files>,
    /// The libraries, then the cartridge.
    modules: Vec<Prepared>,
}

thread_local! {
    static HOST: RefCell<Host> = RefCell::new(Host {
        console: Console::new(),
        transfer: vec![0; MAX_TRANSFER],
        rgba: vec![0; PIXELS * 4],
        script: InputScript::default(),
        buffer: Vec::new(),
        cart_id: 0,
        files: Arc::default(),
        modules: Vec::new(),
    });
}

fn with<R>(f: impl FnOnce(&mut Host) -> R) -> R {
    HOST.with_borrow_mut(f)
}

macro_rules! forward {
    ($($name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)*) => {$(
        #[allow(clippy::too_many_arguments)]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) $(-> $ret)? {
            with(|h| h.console.$name($($arg),*))
        }
    )*};
}

// Part of the ABI, called straight from the cartridge.
forward! {
    clear(color: i32);
    set_color(index: i32, rgb: i32);
    rect(x: i32, y: i32, w: i32, h: i32, color: i32);
    button(button: i32) -> i32;
    button_pressed(button: i32) -> i32;
    mouse(part: i32) -> i32;
    capture_mouse(on: i32);
    show_cursor(shown: i32);
    draw_to(plane: i32);
    plane_off(plane: i32);
    plane_bitmap(plane: i32);
    plane_tiles(plane: i32, columns: i32, rows: i32, size: i32) -> i32;
    set_tile(plane: i32, column: i32, row: i32, image: i32, flags: i32);
    tile(plane: i32, column: i32, row: i32) -> i32;
    scroll(plane: i32, x: i32, y: i32);
    scroll_line(plane: i32, line: i32, offset: i32);
    transform(plane: i32, x: f32, y: f32, angle: f32, zoom: f32);
    floor(plane: i32, x: f32, y: f32, angle: f32, height: f32, horizon: i32);
    sprite_full(image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32, origin: i32, origin_x: i32, origin_y: i32, colors: i32);
    plane_colors(plane: i32, colors: i32);
    image_size(image: i32) -> i32;
    model_size(model: i32) -> i32;
    texture(index: i32, part: i32) -> i32;
    frame() -> i32;
    random() -> i32;
    tune_sound(sound: i32, note: f32, volume: i32, pan: i32);
    stop_sound(sound: i32);
    stop_music();
}

// Part of the ABI, called by the page after it filled `transfer`.
#[unsafe(no_mangle)]
pub extern "C" fn load_image_block(id: i32, w: i32, h: i32, len: usize) -> i32 {
    with(|h_| i32::from(h_.console.load_image(id, w, h, &h_.transfer[..len])))
}

#[unsafe(no_mangle)]
pub extern "C" fn draw_pixels_block(x: i32, y: i32, w: i32, h: i32, len: usize) -> i32 {
    with(|host| i32::from(host.console.draw_pixels(x, y, w, h, &host.transfer[..len])))
}

/// Copies an image to `transfer`. Returns its number of pixels, or -1 when there is none.
#[unsafe(no_mangle)]
pub extern "C" fn read_image_block(image: i32) -> i32 {
    with(|h| match h.console.image_pixels(image) {
        Some(pixels) => {
            h.transfer[..pixels.len()].copy_from_slice(pixels);
            pixels.len() as i32
        }
        None => -1,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn set_map_block(plane: i32, len: usize) -> i32 {
    with(|h| i32::from(h.console.set_map(plane, &h.transfer[..len])))
}

#[unsafe(no_mangle)]
pub extern "C" fn text_block(len: usize, x: i32, y: i32, color: i32) {
    with(|h| h.console.text(&h.transfer[..len], x, y, color))
}

#[unsafe(no_mangle)]
pub extern "C" fn text_full_block(len: usize, x: i32, y: i32, color: i32, font: i32, zoom: i32, colors: i32) {
    with(|h| h.console.text_full(&h.transfer[..len], x, y, color, font, zoom, colors))
}

#[unsafe(no_mangle)]
pub extern "C" fn load_sprites_block(len: usize) -> i32 {
    with(|h| h.console.load_sprites(&h.transfer[..len]))
}

#[unsafe(no_mangle)]
pub extern "C" fn unload_sprites_block(len: usize) -> i32 {
    with(|h| h.console.unload_sprites(&h.transfer[..len]))
}

#[unsafe(no_mangle)]
pub extern "C" fn sheet_image_block(len: usize, index: i32) -> i32 {
    with(|h| h.console.sheet_image(&h.transfer[..len], index))
}

/// Number of bytes left in `transfer`: a column and a row for each cell, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn map_cells_block(len: usize, letter: i32) -> i32 {
    with(|h| match h.console.map_cells(&h.transfer[..len], letter) {
        Some(cells) => {
            h.transfer[..cells.len()].copy_from_slice(&cells);
            cells.len() as i32
        }
        None => -1,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn animation_image_block(len: usize, since: i32) -> i32 {
    with(|h| h.console.animation_image(&h.transfer[..len], since))
}

#[unsafe(no_mangle)]
pub extern "C" fn cursor_block(len: usize, origin: i32, origin_x: i32, origin_y: i32) -> i32 {
    with(|h| h.console.cursor(&h.transfer[..len], origin, origin_x, origin_y))
}

#[unsafe(no_mangle)]
pub extern "C" fn color_list_block(len: usize) -> i32 {
    with(|h| h.console.color_list(&h.transfer[..len]))
}

#[unsafe(no_mangle)]
pub extern "C" fn font_block(len: usize) -> i32 {
    with(|h| h.console.font(&h.transfer[..len]))
}

#[unsafe(no_mangle)]
pub extern "C" fn use_palette_block(len: usize) -> i32 {
    with(|h| h.console.use_palette(&h.transfer[..len]))
}

/// The name of the second palette follows the one of the first.
#[unsafe(no_mangle)]
pub extern "C" fn mix_palettes_block(from: usize, to: usize, part: f32) -> i32 {
    with(|h| h.console.mix_palettes(&h.transfer[..from], &h.transfer[from..from + to], part))
}

#[unsafe(no_mangle)]
pub extern "C" fn color_block(len: usize) -> i32 {
    with(|h| h.console.color(&h.transfer[..len]))
}

#[unsafe(no_mangle)]
pub extern "C" fn model_block(len: usize) -> i32 {
    with(|h| h.console.model(&h.transfer[..len]))
}

#[unsafe(no_mangle)]
pub extern "C" fn materials_block(len: usize) -> i32 {
    with(|h| h.console.materials(&h.transfer[..len]))
}

/// Leaves the cubes in `transfer`, and returns their number, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn read_model_block(model: i32, materials: i32) -> i32 {
    with(|h| match h.console.read_model(model, materials) {
        Some(cubes) => {
            h.transfer[..cubes.len()].copy_from_slice(&cubes);
            cubes.len() as i32
        }
        None => -1,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn show_map_block(plane: i32, len: usize) -> i32 {
    with(|h| h.console.show_map(plane, &h.transfer[..len]))
}

#[unsafe(no_mangle)]
pub extern "C" fn save_block(len: usize) -> i32 {
    with(|h| h.console.save(&h.transfer[..len]))
}

/// Copies the save of the player to `transfer`. Returns its length, or -1 when there is none.
#[unsafe(no_mangle)]
pub extern "C" fn load_block() -> i32 {
    with(|h| match h.console.load() {
        Some(save) => {
            h.transfer[..save.len()].copy_from_slice(save);
            save.len() as i32
        }
        None => -1,
    })
}

/// The page has the files of the game, and the core counts the work.
#[unsafe(no_mangle)]
pub extern "C" fn count_file(bytes: usize) {
    with(|h| h.console.count_file(bytes))
}

#[unsafe(no_mangle)]
pub extern "C" fn log_block(len: usize) {
    with(|h| h.console.log(&h.transfer[..len]))
}

#[unsafe(no_mangle)]
pub extern "C" fn load_sounds_block(len: usize) -> i32 {
    with(|h| h.console.load_sounds(&h.transfer[..len]))
}

/// Sound files are large: they come in `buffer`.
#[unsafe(no_mangle)]
pub extern "C" fn load_wav_block(sample: i32) -> i32 {
    with(|h| h.console.load_wav(sample, &h.buffer))
}

#[unsafe(no_mangle)]
pub extern "C" fn load_sample_block(sample: i32, rate: i32) -> i32 {
    with(|h| h.console.load_sample(sample, rate, &h.buffer))
}

#[unsafe(no_mangle)]
pub extern "C" fn play_sound_block(len: usize, note: f32, volume: i32, pan: i32) -> i32 {
    with(|h| h.console.play_sound(&h.transfer[..len], note, volume, pan))
}

#[unsafe(no_mangle)]
pub extern "C" fn play_music_block(len: usize, looped: i32) -> i32 {
    with(|h| h.console.play_music(&h.transfer[..len], looped))
}

/// Copies a short text to `transfer` and returns its length.
fn give(h: &mut Host, text: &str) -> usize {
    h.transfer[..text.len()].copy_from_slice(text.as_bytes());
    text.len()
}

#[unsafe(no_mangle)]
pub extern "C" fn language_block() -> usize {
    with(|h| {
        let language = h.console.language().to_owned();
        give(h, &language)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn button_name_block(button: i32) -> usize {
    with(|h| {
        let name = h.console.button_name(button);
        give(h, name)
    })
}

/// Copies the last error to `transfer` and returns its length.
#[unsafe(no_mangle)]
pub extern "C" fn last_error_block() -> usize {
    with(|h| {
        let len = h.console.last_error.len().min(MAX_TRANSFER);
        h.transfer[..len].copy_from_slice(&h.console.last_error.as_bytes()[..len]);
        len
    })
}

// Host only.
/// The sound of the last frame: left and right, 16 bits, one after the other.
#[unsafe(no_mangle)]
pub extern "C" fn sound_ptr() -> *const i16 {
    with(|h| h.console.sound.output().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn transfer_ptr() -> *const u8 {
    with(|h| h.transfer.as_ptr())
}

/// The mouse of the frame about to run. `x` is negative as long as the page does not know where it is.
#[unsafe(no_mangle)]
pub extern "C" fn insert_mouse(x: i32, y: i32, dx: i32, dy: i32, available: i32) {
    let input = MouseInput { position: (x >= 0).then_some((x, y)), motion: (dx, dy), available: available != 0 };
    with(|h| h.console.insert_mouse(input))
}

/// What the players hold: 8 bits each. Before `init`, and before each frame.
#[unsafe(no_mangle)]
pub extern "C" fn insert_devices(devices: u32) {
    with(|h| h.console.insert_devices(player::unpack(devices)))
}

/// The languages of the player are in `transfer`, before `init`.
#[unsafe(no_mangle)]
pub extern "C" fn insert_language(len: usize) {
    with(|h| {
        let wanted = String::from_utf8_lossy(&h.transfer[..len]).into_owned();
        h.console.insert_language(&wanted);
    })
}

/// Where the random numbers start, before `init`.
#[unsafe(no_mangle)]
pub extern "C" fn insert_seed(seed: u32) {
    with(|h| h.console.insert_seed(seed))
}

/// The language that the game was given.
#[unsafe(no_mangle)]
pub extern "C" fn chosen_language() -> usize {
    with(|h| {
        let language = h.console.chosen_language().to_owned();
        give(h, &language)
    })
}

/// The game asks to hold the mouse.
#[unsafe(no_mangle)]
pub extern "C" fn wants_mouse() -> i32 {
    with(|h| i32::from(h.console.wants_mouse()))
}

/// Gives the console the mouse of the script for this frame, and what the players hold.
#[unsafe(no_mangle)]
pub extern "C" fn insert_script(frame: u32) {
    with(|h| {
        h.console.insert_mouse(h.script.mouse(frame));
        h.console.insert_devices(h.script.devices(frame));
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn begin_frame(players_1_2: u32, players_3_4: u32) {
    with(|h| h.console.begin_frame(u64::from(players_1_2) | u64::from(players_3_4) << 32))
}

#[unsafe(no_mangle)]
pub extern "C" fn finish_frame() {
    with(|h| h.console.finish_frame())
}

/// The work of the frame that just ended: see `Console::settle`.
#[unsafe(no_mangle)]
pub extern "C" fn settle(points: f64) {
    with(|h| h.console.settle(points as u64))
}

/// Turns to pass with `wait_turn` before the next frame.
#[unsafe(no_mangle)]
pub extern "C" fn waiting() -> u32 {
    with(|h| h.console.waiting())
}

#[unsafe(no_mangle)]
pub extern "C" fn wait_turn() {
    with(|h| h.console.wait())
}

/// What to say when the game was stopped because its work never ended. Its place is in the buffer.
#[unsafe(no_mangle)]
pub extern "C" fn frozen_message() -> i32 {
    with(|h| {
        let message = crate::frozen_message(&String::from_utf8_lossy(&h.buffer));
        answer(h, Ok(message.into_bytes()))
    })
}

/// Points that `init` may use above those of a frame.
#[unsafe(no_mangle)]
pub extern "C" fn more_to_start() -> f64 {
    MORE_TO_START as f64
}

/// Work done by the console since the last call, in points.
#[unsafe(no_mangle)]
pub extern "C" fn take_work() -> f64 {
    with(|h| h.console.take_work().total() as f64)
}

#[unsafe(no_mangle)]
pub extern "C" fn full_load() -> f64 {
    with(|h| h.console.full_load() as f64)
}

#[unsafe(no_mangle)]
pub extern "C" fn frame_hash() -> u64 {
    with(|h| {
        h.console.draw_picture();
        h.console.frame_hash()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn render_rgba() -> *const u8 {
    with(|h| {
        h.console.draw_picture();
        h.console.write_rgba(&mut h.rgba);
        h.rgba.as_ptr()
    })
}

/// Moves the pending log to `transfer` and returns its length.
#[unsafe(no_mangle)]
pub extern "C" fn take_log() -> usize {
    with(|h| {
        let log = h.console.take_log();
        let len = log.len().min(MAX_TRANSFER);
        h.transfer[..len].copy_from_slice(&log.as_bytes()[..len]);
        len
    })
}

/// Reads an input script from `transfer`, before `init`: it has the language of the player. Returns 0 when it is invalid.
#[unsafe(no_mangle)]
pub extern "C" fn load_script(len: usize) -> i32 {
    with(|h| {
        let text = String::from_utf8_lossy(&h.transfer[..len]);
        match InputScript::parse(&text) {
            Ok(script) => {
                h.console.insert_language(script.language.as_deref().unwrap_or_default());
                h.console.insert_seed(script.seed);
                h.script = script;
                1
            }
            Err(_) => 0,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn script_buttons(frame: u32, half: u32) -> u32 {
    with(|h| (h.script.buttons(frame) >> (32 * (half & 1))) as u32)
}

/// The save in the buffer is the one that the game finds when it starts.
#[unsafe(no_mangle)]
pub extern "C" fn insert_save() {
    with(|h| h.console.insert_save(&h.buffer))
}

/// Moves a save that must be stored to the buffer. Returns its length, or -1 when there is nothing new.
#[unsafe(no_mangle)]
pub extern "C" fn new_save() -> i32 {
    with(|h| match h.console.new_save() {
        Some(save) => {
            h.buffer = save.to_vec();
            h.buffer.len() as i32
        }
        None => -1,
    })
}

/// Makes room for `len` bytes and returns where the page must write them.
#[unsafe(no_mangle)]
pub extern "C" fn buffer_reserve(len: usize) -> *mut u8 {
    with(|h| {
        h.buffer.resize(len, 0);
        h.buffer.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn buffer_ptr() -> *const u8 {
    with(|h| h.buffer.as_ptr())
}

/// Puts a result, or an error message, in the buffer. Errors have a negative length.
fn answer(h: &mut Host, result: Result<Vec<u8>, String>) -> i32 {
    let (bytes, sign) = match result {
        Ok(bytes) => (bytes, 1),
        Err(message) => (message.into_bytes(), -1),
    };
    h.buffer = bytes;
    h.buffer.len() as i32 * sign
}

/// Checks the cartridge in the buffer. Returns its number of modules: the libraries, then itself.
/// `counted` makes them count their work, in the global `__points`.
#[unsafe(no_mangle)]
pub extern "C" fn prepare_cart(counted: i32) -> i32 {
    with(|h| {
        h.cart_id = state::cart_id(&h.buffer);
        h.files = picture_files(&h.buffer);
        h.console.insert_cartridge(h.files.clone());
        match prepare(&h.buffer, counted != 0) {
            Ok(modules) => {
                h.modules = modules;
                h.modules.len() as i32
            }
            Err(message) => answer(h, Err(message)),
        }
    })
}

/// Moves the program of a module to the buffer.
#[unsafe(no_mangle)]
pub extern "C" fn module_wasm(module: usize) -> i32 {
    with(|h| {
        let wasm = std::mem::take(&mut h.modules[module].wasm);
        answer(h, Ok(wasm))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn module_name(module: usize) -> i32 {
    with(|h| {
        let name = h.modules[module].name.clone().into_bytes();
        answer(h, Ok(name))
    })
}

/// Type of a saved global: 0 for i32, 1 for i64, 2 for f32, 3 for f64.
#[unsafe(no_mangle)]
pub extern "C" fn global_type(module: usize, index: usize) -> i32 {
    use wasmparser::ValType;
    with(|h| match h.modules[module].globals.get(index) {
        Some(ValType::I32) => 0,
        Some(ValType::I64) => 1,
        Some(ValType::F32) => 2,
        _ => 3,
    })
}

/// Buffer in, for each module: memory size (4 bytes), globals (8 bytes each), memory.
/// Buffer out: the state file.
#[unsafe(no_mangle)]
pub extern "C" fn save_state() -> i32 {
    with(|h| {
        h.console.draw_picture();
        let mut reader = Reader(&h.buffer);
        let mut read = |globals: usize| {
            let size = reader.u32()? as usize;
            let globals = (0..globals).map(|_| reader.u64()).collect::<Option<_>>()?;
            Some(ModuleState { globals, memory: reader.take(size)?.to_vec() })
        };
        let modules: Option<Vec<_>> = h.modules.iter().map(|m| read(m.globals.len())).collect();
        let result = modules.map(|m| state::encode(h.cart_id, &h.console, &m)).ok_or("incomplete state".into());
        answer(h, result)
    })
}

/// The reverse of `save_state`. The console itself is restored at once.
#[unsafe(no_mangle)]
pub extern "C" fn load_state() -> i32 {
    with(|h| {
        let result = state::decode(h.cart_id, &h.buffer, &h.files).and_then(|state| {
            if !state.modules.iter().map(|m| m.globals.len()).eq(h.modules.iter().map(|m| m.globals.len())) {
                return Err("this save state is damaged".into());
            }
            h.console = state.console;
            let mut out = Vec::new();
            for module in state.modules {
                out.extend((module.memory.len() as u32).to_le_bytes());
                out.extend(module.globals.iter().flat_map(|g| g.to_le_bytes()));
                out.extend(module.memory);
            }
            Ok(out)
        });
        answer(h, result)
    })
}
