//! Functions of the console for games in Rust.
//!
//! The screen has 320x240 pixels and 256 colors. It is made of planes, back to front:
//! 0, 1, 2, 3, then [`WINDOW`], which never scrolls. Color 0 is transparent; behind
//! everything, palette entry 0 is the backdrop. At the start, planes 0 and `WINDOW`
//! are bitmaps and the others are off.
//!
//! A game is a type with the [`Game`] trait, given to the [`game!`] macro.

mod raw {
    // The version is part of the import module name: a console that does not
    // provide this version refuses the cartridge at load time.
    #[link(wasm_import_module = "console_v0")]
    unsafe extern "C" {
        /// Fills the current bitmap plane with a color. 0 makes it transparent.
        pub safe fn clear(color: i32);
        /// Changes a palette entry (0 to 255). `rgb` is 0xRRGGBB.
        pub safe fn set_color(index: i32, rgb: i32);
        /// Fills a rectangle of the current bitmap plane.
        pub safe fn rect(x: i32, y: i32, w: i32, h: i32, color: i32);
        /// Shows an image for this frame only. (x, y) is its top left corner. Flag 1 flips it
        /// horizontally, 2 vertically. At most 512 per frame. See also `sprite_with`.
        pub safe fn sprite(id: i32, x: i32, y: i32, flags: i32);
        pub safe fn button(button: i32) -> i32;
        pub safe fn button_pressed(button: i32) -> i32;
        /// Number of frames since the start.
        pub safe fn frame() -> i32;
        pub safe fn random() -> i32;
        pub safe fn sprite_ex(image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32);
        /// Selects the bitmap plane that receives `clear`, `rect` and `text`. Every frame starts with plane 0.
        pub safe fn draw_to(plane: i32);
        /// Hides a plane and forgets its content.
        pub safe fn plane_off(plane: i32);
        /// Turns a plane into a 320x240 bitmap. It keeps its content between frames.
        pub safe fn plane_bitmap(plane: i32);
        pub safe fn plane_tiles(plane: i32, columns: i32, rows: i32, size: i32) -> i32;
        /// Changes one cell of a tile map. Image -1 empties it. Flag 1 flips horizontally, 2 vertically.
        pub safe fn set_tile(plane: i32, column: i32, row: i32, image: i32, flags: i32);
        /// Image number of a cell, or -1 when it is empty or outside of the map.
        pub safe fn tile(plane: i32, column: i32, row: i32) -> i32;
        /// Shows the plane from its pixel (x, y). Cancels `transform` and `floor`.
        pub safe fn scroll(plane: i32, x: i32, y: i32);
        /// Shifts one screen line (0 to 239) of a plane, for waves and parallax. Stays until changed.
        pub safe fn scroll_line(plane: i32, line: i32, offset: i32);
        /// Shows a plane through a camera above its pixel (x, y), which is at the center of the screen.
        /// `angle` turns the camera clockwise, so the picture turns the other way. A zoom of 2 doubles the size.
        pub safe fn transform(plane: i32, x: f32, y: f32, angle: f32, zoom: f32);
        /// Shows a plane as a floor in perspective, below the screen line `horizon`. The camera is above
        /// pixel (x, y) and looks towards `angle`: 0 is up on the map, 90 is right.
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
        /// Ends the song.
        pub safe fn stop_music();
        pub fn last_error(bytes: *mut u8, len: usize) -> i32;
        pub fn text(bytes: *const u8, len: usize, x: i32, y: i32, color: i32);
        pub fn log(bytes: *const u8, len: usize);
        pub fn watch(name: *const u8, len: usize, value: f64);
        pub fn fail(bytes: *const u8, len: usize);
    }
}

pub use raw::{
    clear, draw_to, floor, frame, plane_bitmap, plane_off, rect, scroll, scroll_line, set_color, set_tile, sprite, sprite_ex, stop_music,
    tile, transform,
};

/// The fixed plane, in front of everything.
pub const WINDOW: i32 = 4;

/// A game: its state, created once, then updated 60 times per second.
pub trait Game {
    /// Loads images and sounds, and returns the first state.
    fn new() -> Self;
    /// Moves the game by one frame, then draws it.
    fn update(&mut self);
}

/// Makes a type with the [`Game`] trait the game of this cartridge: `game!(MyGame);`
#[macro_export]
macro_rules! game {
    ($game:ty) => {
        thread_local!(static GAME: std::cell::RefCell<Option<$game>> = const { std::cell::RefCell::new(None) });

        #[unsafe(no_mangle)]
        pub extern "C" fn init() {
            $crate::report_panics();
            let game = <$game as $crate::Game>::new();
            GAME.set(Some(game));
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn update() {
            GAME.with_borrow_mut(|game| $crate::Game::update(game.as_mut().expect("init runs first")));
        }
    };
}

/// How an image is shown. `..Default::default()` keeps the usual values.
#[derive(Clone, Copy)]
pub struct SpriteOptions {
    pub flip_x: bool,
    pub flip_y: bool,
    /// The plane just behind the sprite. 3 by default: in front of every scrolling plane.
    pub priority: i32,
    /// Degrees, clockwise, around the center of the image.
    pub angle: f32,
    /// 1 is the normal size. The center of the image stays in place.
    pub zoom: f32,
}

impl Default for SpriteOptions {
    fn default() -> Self {
        Self { flip_x: false, flip_y: false, priority: 3, angle: 0.0, zoom: 1.0 }
    }
}

/// Shows an image for this frame only, turned, zoomed, flipped or between two planes.
pub fn sprite_with(image: i32, x: i32, y: i32, options: SpriteOptions) {
    let flags = i32::from(options.flip_x) | i32::from(options.flip_y) << 1;
    sprite_ex(image, x, y, flags, options.priority, options.angle, options.zoom);
}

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

/// True while the button is held.
pub fn button(button: Button) -> bool {
    raw::button(button as i32) != 0
}

/// True only on the frame where the button goes down.
pub fn button_pressed(button: Button) -> bool {
    raw::button_pressed(button as i32) != 0
}

/// Random integer in `0..limit`. Replays give the same numbers.
pub fn random(limit: u32) -> u32 {
    raw::random() as u32 % limit
}

/// Writes in the current bitmap plane. Each character is 4 pixels wide and 5 high, with
/// accents in the 2 lines above `y` and tails in the line below: leave 9 pixels between lines, 7 in capitals
/// without accents. For the width, count `message.chars()`: `len()` counts an accented letter twice.
pub fn text(message: &str, x: i32, y: i32, color: i32) {
    unsafe { raw::text(message.as_ptr(), message.len(), x, y, color) }
}

/// Makes panics readable: without this, a host only sees an `unreachable` trap.
/// [`game!`] does it already.
pub fn report_panics() {
    std::panic::set_hook(Box::new(|info| {
        let message = info.to_string();
        unsafe { raw::fail(message.as_ptr(), message.len()) }
    }));
}

/// Follows a number of the game: `./console run` then tells how it changed, frame by frame.
/// Call it on every update, with the score, the lives, a position... It changes nothing for the player.
pub fn watch(name: &str, value: impl Into<f64>) {
    unsafe { raw::watch(name.as_ptr(), name.len(), value.into()) }
}

/// Writes a line to the log.
pub fn log(message: &str) {
    unsafe { raw::log(message.as_ptr(), message.len()) }
}

/// Turns a plane into a map of 8x8 or 16x16 tiles.
pub fn plane_tiles(plane: i32, columns: i32, rows: i32, size: i32) {
    assert!(raw::plane_tiles(plane, columns, rows, size) != 0, "plane_tiles: 1 to 256 columns and rows, tiles of 8 or 16");
}

/// Fills the whole map with image numbers, row by row. -1 is an empty cell.
pub fn set_map(plane: i32, cells: &[i16]) {
    let ok = unsafe { raw::set_map(plane, cells.as_ptr().cast(), size_of_val(cells)) };
    assert!(ok != 0, "set_map: the plane must be a tile map with exactly {} cells", cells.len());
}

/// Loads an image from palette indices, row by row.
#[track_caller]
pub fn load_pixels(id: i32, w: i32, h: i32, pixels: &[u8]) {
    let ok = unsafe { raw::load_image(id, w, h, pixels.as_ptr(), pixels.len()) };
    assert!(ok != 0, "image {id}: use a number from 0 to 1023, a size of 1 to 256, and one byte per pixel ({w}x{h}, {} given)", pixels.len());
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
/// The format is described in AGENTS.md.
#[track_caller]
pub fn load_sounds(text: &str) {
    heard(unsafe { raw::load_sounds(text.as_ptr(), text.len()) });
}

/// Loads a WAV file as sample 0 to 63, usually with `include_bytes!`. Together, samples hold 2 MB.
#[track_caller]
pub fn load_wav(sample: i32, file: &[u8]) {
    heard(unsafe { raw::load_wav(sample, file.as_ptr(), file.len()) });
}

/// Loads a computed sample, `rate` values per second.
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

/// Plays a sound by its name. 16 sounds are heard together, notes of the song included:
/// beyond that, the one with the lowest priority is cut.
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

    /// Ends the sound, with its release. Needed for the sounds with `length=hold`.
    pub fn stop(self) {
        raw::stop_sound(self.0);
    }
}

/// Plays a song again and again, in place of the current one.
#[track_caller]
pub fn play_music(name: &str) {
    heard(unsafe { raw::play_music(name.as_ptr(), name.len(), 1) });
}

/// Plays a song once, in place of the current one.
#[track_caller]
pub fn play_music_once(name: &str) {
    heard(unsafe { raw::play_music(name.as_ptr(), name.len(), 0) });
}

/// Loads an image drawn as text: `.` is transparent, `0`-`9` and `a`-`z` are colors 0 to 35.
#[track_caller]
pub fn load_image(id: i32, rows: &[&str]) {
    let width = rows.first().map_or(0, |row| row.len());
    for (index, row) in rows.iter().enumerate() {
        assert!(row.len() == width, "image {id}: row {index} has {} pixels, expected {width}", row.len());
    }
    let pixels: Vec<u8> = rows
        .iter()
        .flat_map(|row| row.bytes())
        .map(|c| (c as char).to_digit(36).unwrap_or(0) as u8)
        .collect();
    load_pixels(id, width as i32, rows.len() as i32, &pixels);
}
