//! Safe Rust bindings to the console ABI (prototype, version 0).

mod raw {
    // The version is part of the import module name: a console that does not
    // provide this version refuses the cartridge at load time.
    #[link(wasm_import_module = "console_v0")]
    unsafe extern "C" {
        pub safe fn clear(color: i32);
        pub safe fn set_color(index: i32, rgb: i32);
        pub safe fn rect(x: i32, y: i32, w: i32, h: i32, color: i32);
        pub safe fn sprite(id: i32, x: i32, y: i32, flags: i32);
        pub safe fn button(button: i32) -> i32;
        pub safe fn button_pressed(button: i32) -> i32;
        pub safe fn frame() -> i32;
        pub safe fn random() -> i32;
        pub fn load_sprite(id: i32, w: i32, h: i32, pixels: *const u8, len: usize) -> i32;
        pub fn text(bytes: *const u8, len: usize, x: i32, y: i32, color: i32);
        pub fn log(bytes: *const u8, len: usize);
        pub fn fail(bytes: *const u8, len: usize);
    }
}

pub use raw::{clear, frame, rect, set_color, sprite};

#[derive(Clone, Copy)]
pub enum Button {
    Left,
    Right,
    Up,
    Down,
    A,
    B,
    Start,
    Select,
}

pub fn button(button: Button) -> bool {
    raw::button(button as i32) != 0
}

pub fn button_pressed(button: Button) -> bool {
    raw::button_pressed(button as i32) != 0
}

/// Random integer in `0..limit`.
pub fn random(limit: u32) -> u32 {
    raw::random() as u32 % limit
}

pub fn text(message: &str, x: i32, y: i32, color: i32) {
    unsafe { raw::text(message.as_ptr(), message.len(), x, y, color) }
}

/// Makes panics readable: without this, a host only sees an `unreachable` trap.
/// Call it first in `init`.
pub fn report_panics() {
    std::panic::set_hook(Box::new(|info| {
        let message = info.to_string();
        unsafe { raw::fail(message.as_ptr(), message.len()) }
    }));
}

pub fn log(message: &str) {
    unsafe { raw::log(message.as_ptr(), message.len()) }
}

/// Loads a sprite drawn as text: `.` is transparent, `0`-`9` and `a`-`z` are colors 0 to 35.
pub fn load_sprite(id: i32, rows: &[&str]) {
    let pixels: Vec<u8> = rows
        .iter()
        .flat_map(|row| row.bytes())
        .map(|c| (c as char).to_digit(36).unwrap_or(0) as u8)
        .collect();
    let (w, h) = (rows[0].len() as i32, rows.len() as i32);
    let ok = unsafe { raw::load_sprite(id, w, h, pixels.as_ptr(), pixels.len()) };
    assert!(ok != 0, "invalid sprite {id}: every row must have the same length");
}
