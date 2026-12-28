//! WebAssembly exports of the core. Functions that take only numbers are
//! imported by the cartridge directly. Block transfers go through `transfer`:
//! the page copies cartridge memory there, then calls the matching function.

use crate::{Console, InputScript, MAX_TRANSFER, PIXELS, prepare, state};
use std::cell::RefCell;

struct Host {
    console: Console,
    transfer: Vec<u8>,
    rgba: Vec<u8>,
    script: InputScript,
    /// Large blocks exchanged with the page: cartridges and save states.
    buffer: Vec<u8>,
    cart_id: u64,
    global_types: Vec<wasmparser::ValType>,
}

thread_local! {
    static HOST: RefCell<Host> = RefCell::new(Host {
        console: Console::new(),
        transfer: vec![0; MAX_TRANSFER],
        rgba: vec![0; PIXELS * 4],
        script: InputScript::default(),
        buffer: Vec::new(),
        cart_id: 0,
        global_types: Vec::new(),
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
    sprite(image: i32, x: i32, y: i32, flags: i32);
    button(button: i32) -> i32;
    button_pressed(button: i32) -> i32;
    sprite_ex(image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32);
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
    frame() -> i32;
    random() -> i32;
}

// Part of the ABI, called by the page after it filled `transfer`.
#[unsafe(no_mangle)]
pub extern "C" fn load_image_block(id: i32, w: i32, h: i32, len: usize) -> i32 {
    with(|h_| i32::from(h_.console.load_image(id, w, h, &h_.transfer[..len])))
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
pub extern "C" fn log_block(len: usize) {
    with(|h| h.console.log(&h.transfer[..len]))
}

// Host only.
#[unsafe(no_mangle)]
pub extern "C" fn transfer_ptr() -> *const u8 {
    with(|h| h.transfer.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn begin_frame(buttons: u32) {
    with(|h| h.console.begin_frame(buttons))
}

#[unsafe(no_mangle)]
pub extern "C" fn end_frame() {
    with(|h| h.console.end_frame())
}

#[unsafe(no_mangle)]
pub extern "C" fn frame_hash() -> u64 {
    with(|h| h.console.frame_hash())
}

#[unsafe(no_mangle)]
pub extern "C" fn render_rgba() -> *const u8 {
    with(|h| {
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

/// Reads an input script from `transfer`. Returns 0 when it is invalid.
#[unsafe(no_mangle)]
pub extern "C" fn load_script(len: usize) -> i32 {
    with(|h| {
        let text = String::from_utf8_lossy(&h.transfer[..len]);
        match InputScript::parse(&text) {
            Ok(script) => {
                h.script = script;
                1
            }
            Err(_) => 0,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn script_buttons(frame: u32) -> u32 {
    with(|h| h.script.buttons(frame))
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

/// Replaces the cartridge in the buffer by its checked and prepared version.
#[unsafe(no_mangle)]
pub extern "C" fn prepare_cart() -> i32 {
    with(|h| {
        h.cart_id = state::cart_id(&h.buffer);
        let result = prepare(&h.buffer).map(|prepared| {
            h.global_types = prepared.globals;
            prepared.wasm
        });
        answer(h, result)
    })
}

/// Type of a saved global: 0 for i32, 1 for i64, 2 for f32, 3 for f64.
#[unsafe(no_mangle)]
pub extern "C" fn global_type(index: usize) -> i32 {
    use wasmparser::ValType;
    with(|h| match h.global_types.get(index) {
        Some(ValType::I32) => 0,
        Some(ValType::I64) => 1,
        Some(ValType::F32) => 2,
        _ => 3,
    })
}

/// Buffer in: globals (8 bytes each), then memory. Buffer out: the state file.
#[unsafe(no_mangle)]
pub extern "C" fn save_state(globals: usize) -> i32 {
    with(|h| {
        let (head, memory) = h.buffer.split_at(globals * 8);
        let globals: Vec<u64> = head.as_chunks::<8>().0.iter().map(|g| u64::from_le_bytes(*g)).collect();
        let file = state::encode(h.cart_id, &h.console, &globals, memory);
        answer(h, Ok(file))
    })
}

/// The reverse of `save_state`. The console itself is restored at once.
#[unsafe(no_mangle)]
pub extern "C" fn load_state() -> i32 {
    with(|h| {
        let result = state::decode(h.cart_id, &h.buffer).map(|state| {
            h.console = state.console;
            let mut out: Vec<u8> = state.globals.iter().flat_map(|g| g.to_le_bytes()).collect();
            out.extend(state.memory);
            out
        });
        answer(h, result)
    })
}
