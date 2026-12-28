//! WebAssembly exports of the core. Functions that take only numbers are
//! imported by the cartridge directly. Block transfers go through `transfer`:
//! the page copies cartridge memory there, then calls the matching function.

use crate::{Console, InputScript, MAX_TRANSFER, PIXELS};
use std::cell::RefCell;

struct Host {
    console: Console,
    transfer: Vec<u8>,
    rgba: Vec<u8>,
    script: InputScript,
}

thread_local! {
    static HOST: RefCell<Host> = RefCell::new(Host {
        console: Console::new(),
        transfer: vec![0; MAX_TRANSFER],
        rgba: vec![0; PIXELS * 4],
        script: InputScript::default(),
    });
}

fn with<R>(f: impl FnOnce(&mut Host) -> R) -> R {
    HOST.with_borrow_mut(f)
}

macro_rules! forward {
    ($($name:ident($($arg:ident),*) $(-> $ret:ty)?;)*) => {$(
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: i32),*) $(-> $ret)? {
            with(|h| h.console.$name($($arg),*))
        }
    )*};
}

// Part of the ABI, called straight from the cartridge.
forward! {
    clear(color);
    set_color(index, rgb);
    rect(x, y, w, h, color);
    sprite(id, x, y, flags);
    button(button) -> i32;
    button_pressed(button) -> i32;
    frame() -> i32;
    random() -> i32;
}

// Part of the ABI, called by the page after it filled `transfer`.
#[unsafe(no_mangle)]
pub extern "C" fn load_sprite_block(id: i32, w: i32, h: i32, len: usize) -> i32 {
    with(|h_| i32::from(h_.console.load_sprite(id, w, h, &h_.transfer[..len])))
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
