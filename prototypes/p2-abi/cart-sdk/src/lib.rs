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
        pub safe fn sprite_ex(image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32);
        pub safe fn draw_to(plane: i32);
        pub safe fn plane_off(plane: i32);
        pub safe fn plane_bitmap(plane: i32);
        pub safe fn plane_tiles(plane: i32, columns: i32, rows: i32, size: i32) -> i32;
        pub safe fn set_tile(plane: i32, column: i32, row: i32, image: i32, flags: i32);
        pub safe fn tile(plane: i32, column: i32, row: i32) -> i32;
        pub safe fn scroll(plane: i32, x: i32, y: i32);
        pub safe fn scroll_line(plane: i32, line: i32, offset: i32);
        pub safe fn transform(plane: i32, x: f32, y: f32, angle: f32, zoom: f32);
        pub safe fn floor(plane: i32, x: f32, y: f32, angle: f32, height: f32, horizon: i32);
        pub fn set_map(plane: i32, cells: *const u8, len: usize) -> i32;
        pub fn load_image(id: i32, w: i32, h: i32, pixels: *const u8, len: usize) -> i32;
        pub safe fn image_size(image: i32) -> i32;
        pub fn read_image(image: i32, pixels: *mut u8, len: usize) -> i32;
        pub fn draw_pixels(x: i32, y: i32, w: i32, h: i32, pixels: *const u8, len: usize) -> i32;
        pub fn load_sounds(text: *const u8, len: usize) -> i32;
        pub fn load_wav(sample: i32, file: *const u8, len: usize) -> i32;
        pub fn load_sample(sample: i32, rate: i32, values: *const u8, len: usize) -> i32;
        pub fn play_sound(name: *const u8, len: usize, note: f32, volume: i32, pan: i32) -> i32;
        pub safe fn tune_sound(sound: i32, note: f32, volume: i32, pan: i32);
        pub safe fn stop_sound(sound: i32);
        pub fn play_music(name: *const u8, len: usize, looped: i32) -> i32;
        pub safe fn stop_music();
        pub fn last_error(bytes: *mut u8, len: usize) -> i32;
        pub fn text(bytes: *const u8, len: usize, x: i32, y: i32, color: i32);
        pub fn log(bytes: *const u8, len: usize);
        pub fn fail(bytes: *const u8, len: usize);
    }
}

pub use raw::{
    clear, draw_to, floor, frame, plane_bitmap, plane_off, rect, scroll, scroll_line, set_color, set_tile, sprite, sprite_ex, stop_music,
    tile, transform,
};

/// The fixed plane, in front of everything.
pub const WINDOW: i32 = 4;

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

/// Turns a plane into a map of 8x8 or 16x16 tiles.
pub fn plane_tiles(plane: i32, columns: i32, rows: i32, size: i32) {
    assert!(raw::plane_tiles(plane, columns, rows, size) != 0, "plane_tiles: 1 to 256 columns and rows, tiles of 8 or 16");
}

/// Fills the whole map, row by row. -1 is an empty cell.
pub fn set_map(plane: i32, cells: &[i16]) {
    let ok = unsafe { raw::set_map(plane, cells.as_ptr().cast(), size_of_val(cells)) };
    assert!(ok != 0, "set_map: the plane must be a tile map with exactly {} cells", cells.len());
}

/// Loads an image from palette indices, row by row.
pub fn load_pixels(id: i32, w: i32, h: i32, pixels: &[u8]) {
    let ok = unsafe { raw::load_image(id, w, h, pixels.as_ptr(), pixels.len()) };
    assert!(ok != 0, "invalid image {id}");
}

/// Copies an image to `pixels`. Returns its width and height, or nothing when it does not exist.
pub fn read_image(id: i32, pixels: &mut [u8]) -> Option<(i32, i32)> {
    let size = raw::image_size(id);
    unsafe { raw::read_image(id, pixels.as_mut_ptr(), pixels.len()) };
    (size != 0).then_some((size & 0xffff, size >> 16))
}

/// Copies a block to the current bitmap plane, transparent pixels included.
pub fn draw_pixels(x: i32, y: i32, w: i32, h: i32, pixels: &[u8]) {
    let ok = unsafe { raw::draw_pixels(x, y, w, h, pixels.as_ptr(), pixels.len()) };
    assert!(ok != 0, "draw_pixels: the current plane must be a bitmap, and the size must match the pixels");
}

/// Stops the game with the message of the console when a sound function failed.
#[track_caller]
fn heard(answer: i32) -> i32 {
    if answer < 0 {
        let mut message = vec![0; 1024];
        let len = unsafe { raw::last_error(message.as_mut_ptr(), message.len()) };
        panic!("{}", String::from_utf8_lossy(&message[..len as usize]));
    }
    answer
}

/// Loads every sound and song of the game from text, usually with `include_str!`.
#[track_caller]
pub fn load_sounds(text: &str) {
    heard(unsafe { raw::load_sounds(text.as_ptr(), text.len()) });
}

/// Loads a WAV file as sample 0 to 63, usually with `include_bytes!`.
#[track_caller]
pub fn load_wav(sample: i32, file: &[u8]) {
    heard(unsafe { raw::load_wav(sample, file.as_ptr(), file.len()) });
}

#[track_caller]
pub fn load_sample(sample: i32, rate: i32, values: &[i16]) {
    heard(unsafe { raw::load_sample(sample, rate, values.as_ptr().cast(), size_of_val(values)) });
}

/// How a sound is played. What is not given keeps its usual value.
#[derive(Clone, Copy, Default)]
pub struct SoundOptions {
    /// In semitones: 60 is C4.
    pub note: Option<f32>,
    /// 0 to 100.
    pub volume: Option<i32>,
    /// -100 for the left, 100 for the right.
    pub pan: Option<i32>,
}

/// A sound that was started. Nothing happens once it is over.
#[derive(Clone, Copy)]
pub struct Sound(i32);

#[track_caller]
pub fn play_sound(name: &str, options: SoundOptions) -> Sound {
    let (note, volume, pan) = (options.note.unwrap_or(-1.0), options.volume.unwrap_or(100), options.pan.unwrap_or(0));
    Sound(heard(unsafe { raw::play_sound(name.as_ptr(), name.len(), note, volume, pan) }))
}

impl Sound {
    /// Changes the sound while it plays.
    pub fn tune(self, options: SoundOptions) {
        raw::tune_sound(self.0, options.note.unwrap_or(-1.0), options.volume.unwrap_or(-1), options.pan.unwrap_or(i32::MIN));
    }

    pub fn stop(self) {
        raw::stop_sound(self.0);
    }
}

/// Plays a song again and again, in place of the current one.
#[track_caller]
pub fn play_music(name: &str) {
    heard(unsafe { raw::play_music(name.as_ptr(), name.len(), 1) });
}

#[track_caller]
pub fn play_music_once(name: &str) {
    heard(unsafe { raw::play_music(name.as_ptr(), name.len(), 0) });
}

/// Loads an image drawn as text: `.` is transparent, `0`-`9` and `a`-`z` are colors 0 to 35.
pub fn load_image(id: i32, rows: &[&str]) {
    let pixels: Vec<u8> = rows
        .iter()
        .flat_map(|row| row.bytes())
        .map(|c| (c as char).to_digit(36).unwrap_or(0) as u8)
        .collect();
    load_pixels(id, rows[0].len() as i32, rows.len() as i32, &pixels);
}
