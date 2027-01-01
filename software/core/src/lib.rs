//! Platform independent console core: the same code runs in the browser
//! (compiled to WebAssembly) and in the programs for a computer.

pub mod card;
mod contract;
pub mod font;
mod input;
mod loader;
mod meter;
mod mouse;
mod pace;
mod pictures;
mod planes;
pub mod player;
mod sections;
pub mod shell;
mod sound;
pub mod sprites_text;
pub mod state;
pub mod version;
#[cfg(target_arch = "wasm32")]
mod web;
mod work;

pub use input::{InputScript, PLAYER_BITS, base64};
pub use mouse::MouseInput;
pub use contract::{ABI, FUNCTIONS};
pub use loader::{MAX_MEMORY_PAGES, Prepared, STATE_GLOBAL, prepare, without_files};
pub use meter::{FROZEN, POINTS};
pub use pace::{MORE_TO_START, MOST_POINTS, TURNS_PER_SECOND, frozen_message};
pub use work::{FULL_LOAD, KINDS, Kind, Work};
pub use player::{Device, Devices};
pub use pictures::{MAX_TEXT_ZOOM, MAX_VIDEO_BYTES, picture_files, png_colors};
pub use sound::{BLOCK, MAX_SAMPLES, MAX_SOUND_BYTES, Sound, SoundEvent, VOICES, note_name, without_comments as sounds_without_comments};
pub use sections::{LIBRARY_PREFIX, RESOURCE_PREFIX, compress, pack, resources};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 240;
pub const PIXELS: usize = WIDTH * HEIGHT;
/// Largest block a cartridge may hand over in one call.
pub const MAX_TRANSFER: usize = 128 * 1024;
/// Largest sound file: more than a full sound memory, in stereo and 24 bits.
pub const MAX_SOUND_FILE: usize = 8 * 1024 * 1024;
pub const MAX_IMAGES: usize = 1024;
/// What a game can keep for its player.
pub const MAX_SAVE: usize = 64 * 1024;
/// What a game writes for its author in one frame.
pub const MAX_LOG: usize = 64 * 1024;
/// Longest warning of the console: it may hold a name given by the game.
const MAX_WARNING: usize = 500;
/// Names and values that `watch` takes in one frame, in bytes.
const MAX_WATCHED: usize = 64 * 1024;
/// Where the random numbers start without a seed.
const FIRST_RANDOM: u32 = 0x2545_f491;
/// Saving on this many frames in a row is a mistake.
const SAVE_STREAK: u32 = 30;
/// Sprites shown in one frame. The next ones are ignored.
pub const MAX_SPRITES: usize = 512;

use std::{collections::HashSet, sync::Arc};

use planes::{PLANES, Plane, WINDOW};

/// Pixels used by sprites and tiles.
#[derive(Clone, Default)]
pub(crate) struct Image {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

/// A sprite waiting for the end of the frame.
struct Sprite {
    image: usize,
    x: i32,
    y: i32,
    flags: i32,
    priority: usize,
    angle: f64,
    zoom: f64,
    origin: Origin,
    colors: Option<pictures::Table>,
}

/// Point of the image that is placed at the position of the sprite, and that stays there when it turns.
#[derive(Clone, Copy)]
enum Origin {
    /// Placed by the top left corner, turned around the center.
    Usual,
    /// Parts of the width and of the height, in halves.
    Half(u8, u8),
    /// In pixels, from the top left corner.
    Point(i32, i32),
}

impl Origin {
    fn new(kind: i32, x: i32, y: i32) -> Self {
        match kind {
            1..=9 => Self::Half((kind as u8 - 1) % 3, (kind as u8 - 1) / 3),
            10 => Self::Point(x, y),
            _ => Self::Usual,
        }
    }
}

/// Those of player 1, the only one with a mouse.
const MOUSE_BUTTONS: u64 = 1 << mouse::CLICK | 1 << mouse::RIGHT_CLICK;

pub struct Console {
    screen: Vec<u8>,
    palette: [u32; 256],
    images: Vec<Image>,
    planes: Vec<Plane>,
    /// Pictures loaded by name.
    library: pictures::Library,
    sprites: Vec<Sprite>,
    /// What the last frame shows above its planes, until its picture is drawn.
    shown: Vec<Sprite>,
    cursor: Option<mouse::Shown>,
    /// The picture of the last frame is not drawn yet.
    undrawn: bool,
    /// Plane that receives `clear`, `rect` and `text`.
    target: usize,
    pub sound: sound::Sound,
    /// Buttons of all the players, 16 bits each.
    buttons: u64,
    previous_buttons: u64,
    /// Players of the game, or 0 when it does not tell.
    players: u32,
    /// What each of them holds.
    devices: Devices,
    /// Those of the game, and the one of this player among them.
    languages: Vec<String>,
    language: usize,
    mouse: mouse::Mouse,
    save: Option<Vec<u8>>,
    /// The host has not stored the last save yet.
    save_changed: bool,
    /// Frames in a row that saved something, and the last one.
    save_streak: (u32, u32),
    frame: u32,
    pace: pace::Pace,
    random_state: u32,
    log: String,
    /// Something was left out of it.
    log_full: bool,
    /// `cart.txt` exists, and does not say `debug=yes`.
    log_refused: bool,
    /// Why the last sound function failed.
    pub last_error: String,
    /// Mistakes that would otherwise only show as something missing. Each is logged once.
    warned: HashSet<String>,
    /// Values given by the game to `watch`, when the host wants them.
    pub watched: Option<Vec<(String, f64)>>,
    /// Bytes that it can still take in this frame.
    watch_left: usize,
    /// Sprites asked for in the last frame, for the reports.
    pub sprite_count: usize,
    /// Done for the game since the host last asked. Not in save states.
    work: Work,
}

impl Default for Console {
    fn default() -> Self {
        Self::new()
    }
}

/// RGB 3-3-2, so every index is usable without setup.
pub fn default_palette() -> [u32; 256] {
    std::array::from_fn(|index| {
        let i = index as u32;
        let (r, g, b) = ((i >> 5) & 7, (i >> 2) & 7, i & 3);
        ((r * 255 / 7) << 16) | ((g * 255 / 7) << 8) | (b * 255 / 3)
    })
}

impl Console {
    pub fn new() -> Self {
        Self {
            screen: vec![0; PIXELS],
            palette: default_palette(),
            images: vec![Image::default(); MAX_IMAGES],
            planes: (0..PLANES).map(|p| Plane::new(p == 0 || p == WINDOW)).collect(),
            library: pictures::Library::default(),
            sprites: Vec::new(),
            shown: Vec::new(),
            cursor: None,
            undrawn: false,
            target: 0,
            sound: sound::Sound::new(),
            buttons: 0,
            previous_buttons: 0,
            players: 0,
            devices: Devices::default(),
            languages: Vec::new(),
            language: 0,
            mouse: mouse::Mouse::default(),
            save: None,
            save_changed: false,
            save_streak: (0, 0),
            frame: 0,
            pace: pace::Pace::default(),
            random_state: FIRST_RANDOM,
            log: String::new(),
            log_full: false,
            log_refused: false,
            last_error: String::new(),
            warned: HashSet::new(),
            watched: None,
            watch_left: MAX_WATCHED,
            sprite_count: 0,
            work: Work::default(),
        }
    }

    // ---- host side ------------------------------------------------------

    /// Latches the buttons for the frame about to run.
    pub fn begin_frame(&mut self, buttons: u64) {
        self.previous_buttons = self.buttons;
        self.buttons = if self.mouse.refused { buttons & !MOUSE_BUTTONS } else { buttons };
        if let Some(mistake) = self.mouse.begin_frame() {
            self.warn(&format!("inputs: {mistake}"));
        }
        self.target = 0;
        self.watch_left = MAX_WATCHED;
    }

    /// Ends the frame, and draws its picture.
    pub fn end_frame(&mut self) {
        self.finish_frame();
        self.draw_picture();
    }

    /// Ends the frame: its sound, and the work of its picture, which only `draw_picture` builds. A host that is late does not
    /// call it for the pictures that nobody will see: the count stays the same.
    pub fn finish_frame(&mut self) {
        for (priority, plane) in self.planes.iter().enumerate() {
            if let Some((kind, points)) = work::plane(plane.shape(priority == WINDOW)) {
                self.work.add(kind, points);
            }
        }
        for sprite in &self.sprites {
            let place = Place::new(&self.images[sprite.image], sprite);
            self.work.add(place.kind, place.points);
        }
        self.place_cursor();
        let missing: Vec<usize> = self.sprites.iter().map(|s| s.image).filter(|i| self.images[*i].width == 0).collect();
        for image in missing {
            self.warn(&format!("sprite: image {image} was never loaded"));
        }
        self.sprite_count = self.sprites.len();
        std::mem::swap(&mut self.sprites, &mut self.shown);
        self.sprites.clear();
        self.undrawn = true;
        self.work.add(Kind::Voices, self.sound.render());
        self.frame = self.frame.wrapping_add(1);
    }

    /// Builds the picture of the last frame, if it is not done yet: each plane, then the sprites of the same priority.
    /// Call it before the next frame, and before `screen`, `frame_hash` or a save state.
    pub fn draw_picture(&mut self) {
        if !std::mem::take(&mut self.undrawn) {
            return;
        }
        self.screen.fill(0);
        for (priority, plane) in self.planes.iter().enumerate() {
            plane.draw(&self.images, priority == WINDOW, &mut self.screen);
            for sprite in self.shown.iter().filter(|s| s.priority == priority) {
                draw_sprite(&mut self.screen, &self.images[sprite.image], sprite);
            }
        }
        self.draw_cursor();
    }

    pub fn screen(&self) -> &[u8] {
        &self.screen
    }

    /// Converts the indexed screen to RGBA bytes.
    pub fn write_rgba(&self, out: &mut [u8]) {
        for (pixel, &index) in out.as_chunks_mut::<4>().0.iter_mut().zip(&self.screen) {
            let rgb = self.palette[index as usize];
            *pixel = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255];
        }
    }

    /// FNV-1a over the screen, the palette and the sound: identical frames, identical hash.
    pub fn frame_hash(&self) -> u64 {
        let palette = self.palette.iter().flat_map(|c| c.to_le_bytes());
        let sound = self.sound.output().iter().flat_map(|v| v.to_le_bytes());
        fnv(self.screen.iter().copied().chain(palette).chain(sound))
    }

    /// Everything a save state must keep. The pending log is not part of it.
    fn to_bytes(&self) -> Vec<u8> {
        let mut out = self.screen.clone();
        out.extend(self.palette.iter().flat_map(|c| c.to_le_bytes()));
        out.extend([self.buttons, self.previous_buttons].iter().flat_map(|v| v.to_le_bytes()));
        out.extend([self.frame, self.random_state].iter().flat_map(|v| v.to_le_bytes()));
        // One more than the size, 0 when there is none.
        out.extend((self.save.as_ref().map_or(0, |s| s.len() + 1) as u32).to_le_bytes());
        out.extend(self.save.iter().flatten());
        for image in &self.images {
            out.extend((image.width as u32).to_le_bytes());
            out.extend((image.height as u32).to_le_bytes());
            out.extend(&image.pixels);
        }
        for plane in &self.planes {
            plane.write(&mut out);
        }
        self.library.write(&mut out);
        self.mouse.write(&mut out);
        self.sound.write(&mut out);
        self.pace.write(&mut out);
        out.extend((self.language as u32).to_le_bytes());
        out.extend(player::pack(self.devices).to_le_bytes());
        out
    }

    /// `files` are those of the cartridge.
    fn from_bytes(bytes: &[u8], files: &Arc<sprites_text::Files>) -> Option<Self> {
        let mut reader = state::Reader(bytes);
        let mut console = Self::new();
        console.screen.copy_from_slice(reader.take(PIXELS)?);
        for color in &mut console.palette {
            *color = reader.u32()?;
        }
        console.buttons = reader.u64()?;
        console.previous_buttons = reader.u64()?;
        console.frame = reader.u32()?;
        console.random_state = reader.u32()?;
        console.save = match reader.u32()? as usize {
            0 => None,
            size if size - 1 <= MAX_SAVE => Some(reader.take(size - 1)?.to_vec()),
            _ => return None,
        };
        console.players = pictures::players(files);
        for image in &mut console.images {
            (image.width, image.height) = (reader.u32()? as usize, reader.u32()? as usize);
            if image.width > 256 || image.height > 256 {
                return None;
            }
            image.pixels = reader.take(image.width * image.height)?.to_vec();
        }
        for plane in &mut console.planes {
            *plane = Plane::read(&mut reader)?;
        }
        console.library = pictures::Library::read(&mut reader, files.clone())?;
        console.mouse = mouse::Mouse::read(&mut reader)?;
        console.mouse.refused = pictures::refuses_mouse(files);
        console.log_refused = pictures::refuses_log(files);
        console.sound = sound::Sound::read(&mut reader)?;
        console.pace = pace::Pace::read(&mut reader, pictures::fps(files))?;
        console.languages = pictures::languages(files);
        console.language = reader.u32()? as usize;
        if console.language >= console.languages.len().max(1) {
            return None;
        }
        console.devices = player::unpack(reader.u32()?);
        reader.0.is_empty().then_some(console)
    }

    /// Different mistakes are few: the limit is for messages that hold changing numbers.
    fn warn(&mut self, message: &str) {
        if self.warned.len() < 50 && self.warned.insert(message.to_owned()) {
            // Even when the messages of the game fill the log: there are few of them.
            self.log.push_str("warning: ");
            self.log.push_str(beginning(message, MAX_WARNING));
            self.log.push('\n');
        }
    }

    // A value that cannot exist does nothing, and its author is told. It never stands for another one: a game that gives it by mistake would change the
    // day that this value gets a meaning.

    fn known_color(&mut self, function: &str, color: i32) -> Option<u8> {
        let known = u8::try_from(color).ok();
        if known.is_none() {
            self.warn(&format!("{function} does nothing: color {color} does not exist, use 0 to 255"));
        }
        known
    }

    fn known_plane(&mut self, function: &str, plane: i32) -> Option<&mut Plane> {
        if !(0..=WINDOW as i32).contains(&plane) {
            self.warn(&format!("{function} does nothing: plane {plane} does not exist, use 0 to 3, or {WINDOW} for WINDOW"));
            return None;
        }
        Some(&mut self.planes[plane as usize])
    }

    fn known_flips(&mut self, function: &str, flags: i32) -> bool {
        let known = (0..=3).contains(&flags);
        if !known {
            self.warn(&format!("{function} does nothing: flags {flags} do not exist, use 0, 1 (flipped horizontally), 2 (vertically) or 3 (both)"));
        }
        known
    }

    fn known_origin(&mut self, function: &str, origin: i32) -> bool {
        let known = (0..=10).contains(&origin);
        if !known {
            self.warn(&format!("{function} does nothing: origin {origin} does not exist, use 0 to 10"));
        }
        known
    }

    /// `colors` is -1, or a number given by `color_list`.
    fn known_colors(&mut self, function: &str, colors: i32) -> bool {
        let known = colors == -1 || self.library.colors(colors).is_some();
        if !known {
            self.warn(&format!("{function} does nothing: color list {colors} does not exist, use a number given by color_list, or -1"));
        }
        known
    }

    /// The pixels that receive `clear`, `rect` and `text`.
    fn canvas(&mut self, function: &str) -> Option<&mut [u8]> {
        if self.planes[self.target].pixels().is_none() {
            let target = self.target;
            self.warn(&format!("{function} does nothing: plane {target} is not a bitmap"));
        }
        self.planes[self.target].pixels()
    }

    pub fn take_log(&mut self) -> String {
        self.log_full = false;
        std::mem::take(&mut self.log)
    }

    // ---- cartridge side (the ABI) ----------------------------------------

    pub fn clear(&mut self, color: i32) {
        let Some(color) = self.known_color("clear", color) else { return };
        if let Some(pixels) = self.canvas("clear") {
            pixels.fill(color);
            self.count(Kind::Clear, work::rect(WIDTH, HEIGHT));
        }
    }

    pub fn set_color(&mut self, index: i32, rgb: i32) {
        let Some(index) = self.known_color("set_color", index) else { return };
        if !(0..=0xff_ffff).contains(&rgb) {
            return self.warn(&format!("set_color does nothing: {rgb:#x} is not a color, use 0x000000 to 0xffffff"));
        }
        self.palette[usize::from(index)] = rgb as u32;
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: i32) {
        let Some(color) = self.known_color("rect", color) else { return };
        let Some(pixels) = self.canvas("rect") else { return };
        let (x0, x1) = clip(x, w, WIDTH);
        let (y0, y1) = clip(y, h, HEIGHT);
        for row in y0..y1 {
            pixels[row * WIDTH + x0..row * WIDTH + x1].fill(color);
        }
        self.count(Kind::Rect, work::rect(x1 - x0, y1 - y0));
    }

    /// Returns false when the arguments do not describe a valid image, or when the memory is full.
    pub fn load_image(&mut self, id: i32, w: i32, h: i32, pixels: &[u8]) -> bool {
        let valid = || {
            if !(0..MAX_IMAGES as i32).contains(&id) {
                return Err(format!("image {id} does not exist: use 0 to {}", MAX_IMAGES - 1));
            }
            if !(1..=256).contains(&w) || !(1..=256).contains(&h) || pixels.len() != (w * h) as usize {
                return Err(format!("image {id}: a size of 1 to 256 and one byte per pixel are needed, got {w}x{h} and {} pixels", pixels.len()));
            }
            let bytes = self.video_bytes() - self.images[id as usize].pixels.len() + pixels.len();
            if bytes > MAX_VIDEO_BYTES {
                return Err(format!("image {id}: the video memory is full, all the images together hold {} KB", MAX_VIDEO_BYTES / 1024));
            }
            Ok(true)
        };
        let result = valid();
        if result.is_ok() {
            self.count(Kind::LoadImage, work::image_loaded(pixels.len()));
            self.check_owner(id);
            self.images[id as usize] = Image {
                width: w as usize,
                height: h as usize,
                pixels: pixels.to_vec(),
            };
        }
        self.answer(result, false)
    }

    /// Width of an image in the low 16 bits, height in the high ones. 0 when there is none.
    pub fn image_size(&self, image: i32) -> i32 {
        self.image(image).map_or(0, |i| (i.width | i.height << 16) as i32)
    }

    pub fn image_pixels(&mut self, image: i32) -> Option<&[u8]> {
        let size = self.image(image).map_or(0, |i| i.pixels.len());
        self.count(Kind::ReadImage, work::image_read(size));
        self.image(image).map(|i| i.pixels.as_slice())
    }

    fn image(&self, image: i32) -> Option<&Image> {
        usize::try_from(image).ok().and_then(|i| self.images.get(i)).filter(|i| i.width > 0)
    }

    /// Copies a block to the current bitmap plane, transparent pixels included.
    pub fn draw_pixels(&mut self, x: i32, y: i32, w: i32, h: i32, pixels: &[u8]) -> bool {
        if !(1..=WIDTH as i32).contains(&w) || !(1..=HEIGHT as i32).contains(&h) || pixels.len() != (w * h) as usize {
            return false;
        }
        let Some(target) = self.planes[self.target].pixels() else { return false };
        let (x0, x1) = clip(x, w, WIDTH);
        let (y0, y1) = clip(y, h, HEIGHT);
        for (row, line) in pixels.chunks_exact(w as usize).enumerate() {
            if let Some(row) = visible(y, row, HEIGHT)
                && x0 < x1
            {
                let from = (x0 as i32 - x) as usize;
                target[row * WIDTH + x0..row * WIDTH + x1].copy_from_slice(&line[from..from + x1 - x0]);
            }
        }
        self.count(Kind::DrawPixels, work::pixels_drawn(x1 - x0, y1 - y0));
        true
    }

    /// Shows an image for this frame. Flag 1 flips horizontally, 2 vertically. `priority` is the plane just behind it. `angle` is in degrees, clockwise.
    /// `origin` tells which point of the image goes to (x, y) and stays there when it turns: 0 to place the top left corner and turn around the
    /// center, 1 to 9 for the corners, the middle of the sides and the center, in reading order (1 is the top left
    /// corner, 5 the center, 8 the middle of the bottom), and 10 for the pixel (`origin_x`, `origin_y`). `colors` is a number given by `color_list`, or -1.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite_full(
        &mut self, image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32, origin: i32, origin_x: i32, origin_y: i32, colors: i32,
    ) {
        if !(0..MAX_IMAGES as i32).contains(&image) {
            self.warn(&format!("sprite: image {image} does not exist, use 0 to {}", MAX_IMAGES - 1));
        } else if self.sprites.len() == MAX_SPRITES {
            self.warn(&format!("sprite: only the first {MAX_SPRITES} of a frame are shown"));
        } else if self.known_flips("sprite", flags) && self.known_plane("sprite", priority).is_some() && self.known_origin("sprite", origin) && self.known_colors("sprite", colors) {
            self.sprites.push(Sprite {
                image: image as usize,
                x,
                y,
                flags,
                priority: priority as usize,
                angle: planes::finite(angle),
                zoom: planes::finite(zoom).clamp(0.0, 64.0),
                origin: Origin::new(origin, origin_x, origin_y),
                colors: self.library.colors(colors),
            });
        }
    }

    /// Selects the bitmap plane that receives `clear`, `rect` and `text`.
    /// Every frame starts with plane 0.
    pub fn draw_to(&mut self, plane: i32) {
        if self.known_plane("draw_to", plane).is_some() {
            self.target = plane as usize;
        }
    }

    pub fn plane_off(&mut self, plane: i32) {
        if let Some(plane) = self.known_plane("plane_off", plane) {
            plane.set_off();
        }
    }

    pub fn plane_bitmap(&mut self, plane: i32) {
        if let Some(plane) = self.known_plane("plane_bitmap", plane) {
            plane.set_bitmap();
            self.count(Kind::Other, work::copied(PIXELS));
        }
    }

    pub fn plane_tiles(&mut self, plane: i32, columns: i32, rows: i32, size: i32) -> i32 {
        let made = self.known_plane("plane_tiles", plane).is_some_and(|plane| plane.set_tiles(columns, rows, size));
        if made {
            self.count(Kind::Other, work::copied(columns as usize * rows as usize * 2));
        }
        i32::from(made)
    }

    pub fn set_tile(&mut self, plane: i32, column: i32, row: i32, image: i32, flags: i32) {
        self.count(Kind::Other, work::CELL);
        if !(-1..MAX_IMAGES as i32).contains(&image) {
            return self.warn(&format!("set_tile does nothing: image {image} does not exist, use 0 to {}, or -1 for an empty cell", MAX_IMAGES - 1));
        }
        if self.known_flips("set_tile", flags)
            && let Some(plane) = self.known_plane("set_tile", plane)
        {
            plane.set_tile(column, row, image, flags);
        }
    }

    pub fn tile(&mut self, plane: i32, column: i32, row: i32) -> i32 {
        self.known_plane("tile", plane).map_or(-1, |plane| plane.tile(column, row))
    }

    pub fn set_map(&mut self, plane: i32, cells: &[u8]) -> bool {
        self.count(Kind::Other, cells.len() as u64 * 4);
        let bad = cells.as_chunks::<2>().0.iter().map(|cell| i16::from_le_bytes(*cell)).find(|image| !(-1..MAX_IMAGES as i16).contains(image));
        if let Some(image) = bad {
            self.warn(&format!("set_map does nothing: image {image} does not exist, use 0 to {}, or -1 for an empty cell", MAX_IMAGES - 1));
            return false;
        }
        self.known_plane("set_map", plane).is_some_and(|plane| plane.set_map(cells))
    }

    pub fn scroll(&mut self, plane: i32, x: i32, y: i32) {
        if let Some(plane) = self.known_plane("scroll", plane) {
            plane.scroll(x, y);
        }
    }

    pub fn scroll_line(&mut self, plane: i32, line: i32, offset: i32) {
        if !(0..HEIGHT as i32).contains(&line) {
            return self.warn(&format!("scroll_line does nothing: line {line} does not exist, use 0 to {}", HEIGHT - 1));
        }
        if let Some(plane) = self.known_plane("scroll_line", plane) {
            plane.scroll_line(line, offset);
        }
    }

    pub fn transform(&mut self, plane: i32, x: f32, y: f32, angle: f32, zoom: f32) {
        self.count(Kind::Other, work::LINES);
        if let Some(plane) = self.known_plane("transform", plane) {
            plane.transform(x, y, angle, zoom);
        }
    }

    pub fn floor(&mut self, plane: i32, x: f32, y: f32, angle: f32, height: f32, horizon: i32) {
        self.count(Kind::Other, work::LINES);
        if let Some(plane) = self.known_plane("floor", plane) {
            plane.floor(x, y, angle, height, horizon);
        }
    }

    /// `bytes` is UTF-8. Line `y` is the top of the capitals: accents go above it.
    pub fn text(&mut self, bytes: &[u8], x: i32, y: i32, color: i32) {
        self.text_full(bytes, x, y, color, -1, 1, -1);
    }

    /// `button` is 0 to 11 for player 1, 16 more for each of the next players: left, right, up, down, A, B, START,
    /// SELECT, X, Y, L, R. 12 and 13 are the left and right buttons of the mouse.
    pub fn button(&mut self, button: i32) -> i32 {
        i32::from(self.known_button("button", button) && self.buttons & button_mask(button) != 0)
    }

    /// Left and right buttons of the mouse: player 1 only. The cross only has a name.
    fn known_button(&mut self, function: &str, button: i32) -> bool {
        let (player, number) = (button.div_euclid(PLAYER_BITS as i32), button.rem_euclid(PLAYER_BITS as i32) as u32);
        let known = (0..card::MAX_PLAYERS as i32).contains(&player)
            && match number {
                mouse::CLICK | mouse::RIGHT_CLICK => player == 0,
                player::CROSS => function == "button_name",
                _ => number < mouse::CLICK,
            };
        if !known {
            self.warn(&format!("{function}: button {button} does not exist, use 0 to 11, and 16 more for each player after the first"));
            return false;
        }
        let player = player as u32 + 1;
        if self.players != 0 && player > self.players {
            let players = self.players;
            self.warn(&format!("button: player {player} has no gamepad, {} says players={players}", card::CARD));
        }
        if button_mask(button) & MOUSE_BUTTONS != 0 {
            self.check_mouse("button");
        }
        true
    }

    /// Keeps up to 64 KB for the player, in place of what was kept before. Returns -1 when it is too long.
    pub fn save(&mut self, bytes: &[u8]) -> i32 {
        if bytes.len() > MAX_SAVE {
            return self.answer(Err(format!("save: {} bytes, the limit is {MAX_SAVE}", bytes.len())), -1);
        }
        self.count(Kind::Other, bytes.len() as u64 * 2);
        if self.save.as_deref() != Some(bytes) {
            self.save = Some(bytes.to_vec());
            self.save_changed = true;
            let (count, last) = self.save_streak;
            let count = if self.frame == last { count } else if self.frame == last.wrapping_add(1) { count + 1 } else { 1 };
            self.save_streak = (count, self.frame);
            if count == SAVE_STREAK {
                self.warn("save: called on every frame with something new, save when a level or a game ends instead");
            }
        }
        0
    }

    /// What `save` kept, in this game or in a previous one.
    pub fn saved(&self) -> Option<&[u8]> {
        self.save.as_deref()
    }

    /// What the game reads of its save: the same, with its work.
    pub fn load(&mut self) -> Option<&[u8]> {
        self.count(Kind::Other, work::copied(self.save.as_ref().map_or(0, Vec::len)));
        self.saved()
    }

    /// Host side: the game read this many bytes of one of its files. Only the host has them.
    pub fn count_file(&mut self, bytes: usize) {
        self.count(Kind::Other, work::copied(bytes));
    }

    /// Host side: the save that the game finds when it starts.
    pub fn insert_save(&mut self, bytes: &[u8]) {
        self.save = Some(bytes[..bytes.len().min(MAX_SAVE)].to_vec());
    }

    /// Host side, before `init`: each seed gives other random numbers. The tests have none, which is the same as 0.
    pub fn insert_seed(&mut self, seed: u32) {
        // Two seeds that follow each other give numbers that have nothing in common.
        let mut x = seed;
        x = (x ^ x >> 16).wrapping_mul(0x85eb_ca6b);
        x = (x ^ x >> 13).wrapping_mul(0xc2b2_ae35);
        let start = FIRST_RANDOM ^ x ^ x >> 16;
        // From 0, every number would be 0.
        self.random_state = if start == 0 { FIRST_RANDOM } else { start };
    }

    /// Host side: a save that must be stored.
    pub fn new_save(&mut self) -> Option<&[u8]> {
        std::mem::take(&mut self.save_changed).then_some(self.save.as_deref()).flatten()
    }

    /// True only on the frame where the button goes down.
    pub fn button_pressed(&mut self, button: i32) -> i32 {
        i32::from(self.known_button("button_pressed", button) && self.buttons & !self.previous_buttons & button_mask(button) != 0)
    }

    pub fn frame(&self) -> i32 {
        self.frame as i32
    }

    /// Xorshift32: the only source of randomness a cartridge gets.
    pub fn random(&mut self) -> i32 {
        let mut x = self.random_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.random_state = x;
        x as i32
    }

    /// Follows a value of the game, for whoever tests it. Changes nothing else.
    pub fn watch(&mut self, name: &[u8], value: f64) {
        let Some(watched) = &mut self.watched else { return };
        let size = name.len() + size_of::<(String, f64)>();
        if size > self.watch_left {
            return self.warn(&format!("watch: more than {} KB of names and values in one frame, the rest is lost", MAX_WATCHED / 1024));
        }
        self.watch_left -= size;
        watched.push((String::from_utf8_lossy(name).into_owned(), value));
    }

    /// A message of the game for its author: refused without `debug=yes`, so that no player ever receives it.
    pub fn log(&mut self, bytes: &[u8]) {
        if self.log_refused {
            self.warn("log writes nothing: cart.txt needs the line debug=yes, while you look for a mistake");
        } else {
            self.write_log(&String::from_utf8_lossy(bytes));
        }
    }

    fn write_log(&mut self, message: &str) {
        if self.log_full {
            return;
        }
        let left = MAX_LOG.saturating_sub(self.log.len() + 1);
        self.log.push_str(beginning(message, left));
        self.log.push('\n');
        if message.len() > left {
            self.log_full = true;
            self.log.push_str(&format!("warning: log: more than {} KB in one frame, the rest is lost\n", MAX_LOG / 1024));
        }
    }
}

/// At most `limit` bytes of a text, without cutting a character.
fn beginning(text: &str, limit: usize) -> &str {
    &text[..text.floor_char_boundary(limit)]
}

pub fn fnv(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Where a sprite goes on the screen, and the work that it takes.
struct Place {
    kind: Kind,
    points: u64,
    left: i32,
    top: i32,
    /// Point of the shown image that does not move.
    pivot: (f64, f64),
    /// Sine and cosine of a sprite that is turned or zoomed.
    turn: Option<(f64, f64)>,
    /// The part of the screen to look at.
    rows: std::ops::Range<usize>,
    columns: std::ops::Range<usize>,
}

impl Place {
    fn new(image: &Image, sprite: &Sprite) -> Self {
        let (w, h) = (image.width, image.height);
        let (flip_x, flip_y) = (sprite.flags & 1 != 0, sprite.flags & 2 != 0);
        // Where the point that does not move is on the screen.
        let half = |parts: u8, side: usize| f64::from(parts) * side as f64 / 2.0;
        let (pivot_x, pivot_y) = match sprite.origin {
            Origin::Usual => (half(1, w), half(1, h)),
            Origin::Half(x, y) => (half(x, w), half(y, h)),
            Origin::Point(x, y) => (f64::from(x), f64::from(y)),
        };
        let pivot_x = if flip_x { w as f64 - pivot_x } else { pivot_x };
        let pivot_y = if flip_y { h as f64 - pivot_y } else { pivot_y };
        // With an odd size, the pixel in the middle is the one at (x, y): a small part placed at the same point as a larger one,
        // even or odd, moves on the same frames. Conversions from floating point numbers saturate.
        let place = |position: i32, pivot: f64| (f64::from(position) - pivot).ceil() as i32;
        let (left, top) = match sprite.origin {
            Origin::Usual => (sprite.x, sprite.y),
            _ => (place(sprite.x, pivot_x), place(sprite.y, pivot_y)),
        };
        let nothing = Self { kind: Kind::Sprite, points: work::SPRITE, left, top, pivot: (pivot_x, pivot_y), turn: None, rows: 0..0, columns: 0..0 };
        if w == 0 {
            return nothing;
        }
        if sprite.angle == 0.0 && sprite.zoom == 1.0 {
            // Only what is on the screen: a sprite outside costs nothing.
            let (first_row, last_row) = clip(top, h as i32, HEIGHT);
            let (first_column, last_column) = clip(left, w as i32, WIDTH);
            let points = work::SPRITE + work::straight((last_row - first_row) * (last_column - first_column));
            return Self { points, rows: first_row..last_row, columns: first_column..last_column, ..nothing };
        }
        if sprite.zoom < 1.0 / 64.0 {
            return Self { kind: Kind::TurnedSprite, ..nothing };
        }
        let (sin, cos) = planes::rotation(sprite.angle);
        let (center_x, center_y) = (f64::from(left) + pivot_x, f64::from(top) + pivot_y);
        let corners = [(0.0, 0.0), (w as f64, 0.0), (0.0, h as f64), (w as f64, h as f64)].map(|(x, y)| {
            let (dx, dy) = ((x - pivot_x) * sprite.zoom, (y - pivot_y) * sprite.zoom);
            (center_x + dx * cos - dy * sin, center_y + dx * sin + dy * cos)
        });
        let range = |side: fn((f64, f64)) -> f64, limit: usize| {
            let clamp = |v: f64| v.clamp(0.0, limit as f64) as usize;
            let (low, high) = corners.iter().fold((f64::MAX, f64::MIN), |(low, high), c| (low.min(side(*c)), high.max(side(*c))));
            clamp(low - 1.0)..clamp(high + 2.0)
        };
        let (rows, columns) = (range(|c| c.1, HEIGHT), range(|c| c.0, WIDTH));
        let pixels = rows.len() * columns.len();
        let points = work::SPRITE + if (sin, cos) == (0.0, 1.0) { work::zoomed(pixels) } else { work::turned(pixels) };
        Self { kind: Kind::TurnedSprite, points, turn: Some((sin, cos)), rows, columns, ..nothing }
    }
}

fn draw_sprite(screen: &mut [u8], image: &Image, sprite: &Sprite) {
    let place = Place::new(image, sprite);
    match place.turn {
        None => draw_straight(screen, image, sprite, place),
        Some((0.0, 1.0)) => draw_zoomed(screen, image, sprite, place),
        Some(turn) => draw_turned(screen, image, sprite, place, turn),
    }
}

/// Reads the image as the sprite shows it: flipped, with its list of colors.
fn reader<'a>(image: &'a Image, sprite: &'a Sprite) -> impl Fn(usize, usize) -> u8 + 'a {
    let (w, h) = (image.width, image.height);
    let (flip_x, flip_y) = (sprite.flags & 1 != 0, sprite.flags & 2 != 0);
    move |x, y| {
        let x = if flip_x { w - 1 - x } else { x };
        let y = if flip_y { h - 1 - y } else { y };
        let color = image.pixels[y * w + x];
        sprite.colors.as_ref().map_or(color, |table| table[usize::from(color)])
    }
}

fn draw_straight(screen: &mut [u8], image: &Image, sprite: &Sprite, place: Place) {
    let read = reader(image, sprite);
    let Place { left, top, rows, columns, .. } = place;
    let inside = |position: usize, origin: i32| (position as i64 - i64::from(origin)) as usize;
    for row in rows {
        let line = &mut screen[row * WIDTH + columns.start..row * WIDTH + columns.end];
        for (pixel, sx) in line.iter_mut().zip(inside(columns.start, left)..) {
            let color = read(sx, inside(row, top));
            if color != 0 {
                *pixel = color;
            }
        }
    }
}

/// The same pixels as `draw_turned` with an angle of 0. Columns and lines do not depend on each other: each one looks for its place in the image once.
fn draw_zoomed(screen: &mut [u8], image: &Image, sprite: &Sprite, place: Place) {
    let read = reader(image, sprite);
    let Place { left, top, pivot: (pivot_x, pivot_y), rows, columns, .. } = place;
    let source = |position: usize, origin: i32, pivot: f64, side: usize| {
        let at = (position as f64 + 0.5 - (f64::from(origin) + pivot)) / sprite.zoom + pivot;
        (at >= 0.0 && at < side as f64).then_some(at as usize)
    };
    // The columns that show the image follow each other.
    let mut sources = [0; WIDTH];
    let (mut first, mut count) = (columns.start, 0);
    for column in columns {
        if let Some(sx) = source(column, left, pivot_x, image.width) {
            if count == 0 {
                first = column;
            }
            sources[count] = sx;
            count += 1;
        }
    }
    for row in rows {
        let Some(sy) = source(row, top, pivot_y, image.height) else { continue };
        let line = &mut screen[row * WIDTH + first..][..count];
        for (pixel, &sx) in line.iter_mut().zip(&sources) {
            let color = read(sx, sy);
            if color != 0 {
                *pixel = color;
            }
        }
    }
}

/// Every screen pixel around the image looks up its source pixel.
fn draw_turned(screen: &mut [u8], image: &Image, sprite: &Sprite, place: Place, (sin, cos): (f64, f64)) {
    let read = reader(image, sprite);
    let Place { left, top, pivot: (pivot_x, pivot_y), rows, columns, .. } = place;
    let (w, h) = (image.width as f64, image.height as f64);
    let (center_x, center_y) = (f64::from(left) + pivot_x, f64::from(top) + pivot_y);
    let turned = |position: usize, center: f64| {
        let distance = (position as f64 + 0.5 - center) / sprite.zoom;
        (distance * cos, distance * sin)
    };
    // What only depends on the column is computed once: divisions are slow.
    let mut steps = [(0.0, 0.0); WIDTH];
    for column in columns.clone() {
        steps[column] = turned(column, center_x);
    }
    for row in rows {
        let (dy_cos, dy_sin) = turned(row, center_y);
        for column in columns.clone() {
            let (dx_cos, dx_sin) = steps[column];
            let (sx, sy) = (dx_cos + dy_sin + pivot_x, dy_cos - dx_sin + pivot_y);
            if sx >= 0.0 && sy >= 0.0 && sx < w && sy < h {
                let color = read(sx as usize, sy as usize);
                if color != 0 {
                    screen[row * WIDTH + column] = color;
                }
            }
        }
    }
}

fn button_mask(button: i32) -> u64 {
    u32::try_from(button).ok().and_then(|b| 1u64.checked_shl(b)).unwrap_or(0)
}

/// Clips a span to `0..limit`, without overflowing on extreme values.
fn clip(start: i32, length: i32, limit: usize) -> (usize, usize) {
    let end = i64::from(start) + i64::from(length.max(0));
    let clamp = |v: i64| v.clamp(0, limit as i64) as usize;
    let (from, to) = (clamp(i64::from(start)), clamp(end));
    (from, to.max(from))
}

fn visible(origin: i32, offset: usize, limit: usize) -> Option<usize> {
    let position = usize::try_from(i64::from(origin) + offset as i64).ok()?;
    (position < limit).then_some(position)
}

/// Short forms for the tests.
#[cfg(test)]
impl Console {
    fn sprite(&mut self, image: i32, x: i32, y: i32, flags: i32) {
        self.sprite_full(image, x, y, flags, 3, 0.0, 1.0, 0, 0, 0, -1);
    }

    fn turned_sprite(&mut self, image: i32, x: i32, y: i32, priority: i32, angle: f32, zoom: f32) {
        self.sprite_full(image, x, y, 0, priority, angle, zoom, 0, 0, 0, -1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprites_are_cut_at_the_edges_of_the_screen() {
        let mut console = Console::new();
        let pixels: Vec<u8> = (0..15).map(|i| if i % 4 == 0 { 0 } else { i }).collect();
        console.load_image(1, 5, 3, &pixels);
        let (width, height) = (WIDTH as i32, HEIGHT as i32);
        for (x, y) in [(-5, 0), (-4, -2), (0, -3), (10, 20), (width - 1, 7), (width, 7), (width - 2, height - 1), (3, height), (i32::MIN, 0), (i32::MAX, i32::MAX)] {
            for flags in 0..4 {
                let mut expected = vec![0; WIDTH * HEIGHT];
                for (i, &color) in pixels.iter().enumerate() {
                    let (sx, sy) = (i as i64 % 5, i as i64 / 5);
                    let sx = if flags & 1 != 0 { 4 - sx } else { sx };
                    let sy = if flags & 2 != 0 { 2 - sy } else { sy };
                    let (column, row) = (i64::from(x) + sx, i64::from(y) + sy);
                    if color != 0 && (0..WIDTH as i64).contains(&column) && (0..HEIGHT as i64).contains(&row) {
                        expected[row as usize * WIDTH + column as usize] = color;
                    }
                }
                console.sprite(1, x, y, flags);
                console.end_frame();
                assert!(console.screen() == expected, "at {x}, {y} with flags {flags}");
            }
        }
    }

    fn count(console: &mut Console, color: u8) -> usize {
        console.end_frame();
        console.screen().iter().filter(|&&p| p == color).count()
    }

    #[test]
    fn each_seed_gives_other_numbers() {
        let first = |seed: Option<u32>| {
            let mut console = Console::new();
            seed.into_iter().for_each(|seed| console.insert_seed(seed));
            [console.random(), console.random(), console.random()]
        };
        assert_eq!(first(None), first(Some(0)));
        let all: std::collections::HashSet<_> = (0..1000).chain([u32::MAX]).flat_map(|seed| first(Some(seed))).collect();
        assert_eq!(all.len(), 1001 * 3);
    }

    #[test]
    fn what_a_game_writes_in_one_frame_has_a_limit() {
        let mut console = Console::new();
        for _ in 0..3 {
            console.log(&"é".repeat(25_000).into_bytes());
        }
        console.clear(256);
        console.log(b"lost");
        console.warn(&"x".repeat(MAX_TRANSFER));
        let log = console.take_log();
        assert!(log.len() < MAX_LOG + 2 * MAX_WARNING && !log.contains("lost\nlost"), "{}", log.len());
        assert!(log.contains("more than 64 KB in one frame") && log.contains("color 256 does not exist"));
        console.log(b"again");
        assert_eq!(console.take_log(), "again\n");
        console.watched = Some(vec![]);
        console.begin_frame(0);
        for _ in 0..3 {
            console.watch(&[b'a'; 30_000], 1.0);
        }
        assert_eq!(console.watched.as_ref().unwrap().len(), 2);
        assert!(console.take_log().contains("watch: more than 64 KB"));
    }

    #[test]
    fn silent_mistakes_are_logged_once() {
        let mut console = Console::new();
        for _ in 0..3 {
            console.sprite(5, 0, 0, 0);
            console.sprite(-1, 0, 0, 0);
            console.draw_to(2);
            console.rect(0, 0, 1, 1, 1);
            console.draw_to(0);
            console.text("中".as_bytes(), 0, 0, 1);
            console.end_frame();
        }
        let log = console.take_log();
        assert_eq!(log.lines().count(), 4, "{log}");
        for part in ["image 5 was never loaded", "image -1 does not exist", "rect does nothing: plane 2", "no character"] {
            assert!(log.contains(part), "{log}");
        }
    }

    #[test]
    fn zoomed_sprites_have_the_pixels_of_turned_ones() {
        let pixels: Vec<u8> = (0..19 * 14).map(|i| if i % 5 == 0 { 0 } else { (i % 250) as u8 }).collect();
        let image = Image { width: 19, height: 14, pixels: pixels.into() };
        let table = std::sync::Arc::new(std::array::from_fn(|i| if i % 7 == 0 { 0 } else { 255 - i as u8 }));
        let origins = [Origin::Usual, Origin::Half(0, 0), Origin::Half(1, 2), Origin::Half(2, 1), Origin::Point(-7, 300), Origin::Point(3, 5)];
        let mut drawn = 0;
        for round in 0..6000usize {
            let zoom = [1.0 / 64.0, 0.1, 0.5, 0.999, 1.0, 1.5, 2.0, std::f64::consts::E, 7.3, 64.0][round % 10] * if round % 3 == 0 { 1.0 } else { 1.0 + (round % 97) as f64 / 1000.0 };
            let place = |step: usize, size: usize| ((round * step) % (size + 200)) as i32 - 100;
            let (x, y) = match round % 50 {
                0 => (i32::MIN, 10),
                1 => (10, i32::MAX),
                _ => (place(37, WIDTH), place(53, HEIGHT)),
            };
            let colors = (round % 4 == 0).then(|| std::sync::Arc::clone(&table));
            let sprite = Sprite { image: 0, x, y, flags: (round / 7 % 4) as i32, priority: 3, angle: 0.0, zoom, origin: origins[round % 6], colors };
            let (mut fast, mut slow) = (vec![1; WIDTH * HEIGHT], vec![1; WIDTH * HEIGHT]);
            draw_sprite(&mut fast, &image, &sprite);
            draw_turned(&mut slow, &image, &sprite, Place::new(&image, &sprite), (0.0, 1.0));
            assert!(fast == slow, "zoom {zoom} at {x}, {y}");
            drawn += usize::from(fast.iter().any(|&color| color != 1));
        }
        assert!(drawn > 2000, "{drawn}");
    }

    #[test]
    fn impossible_values_do_nothing_and_are_named() {
        let mut console = Console::new();
        console.load_image(0, 8, 8, &[7; 64]);
        console.plane_tiles(1, 2, 2, 8);
        console.set_tile(1, 0, 0, 0, 0);
        console.scroll(2, 5, 5);
        console.rect(0, 100, 20, 20, 9);
        let before = state::encode(1, &console, &[]);
        for wrong in [i32::MIN, -2, 256, 1 << 24, i32::MAX] {
            console.set_color(wrong, 0);
            console.set_color(1, if wrong == 256 { -1 } else { wrong });
            console.clear(wrong);
            console.rect(0, 0, 320, 240, wrong);
            console.text(b"A", 0, 0, wrong);
            console.text_full(b"A", 0, 0, 1, -1, wrong, -1);
            console.text_full(b"A", 0, 0, 1, -1, 1, wrong);
            console.text_full(b"A", 0, 0, 1, wrong, 1, -1);
            console.draw_to(wrong);
            console.plane_off(wrong);
            console.plane_bitmap(wrong);
            console.plane_colors(wrong, -1);
            console.plane_colors(1, wrong);
            console.scroll(wrong, 1, 1);
            console.scroll_line(wrong, 1, 1);
            console.scroll_line(1, wrong, 1);
            console.transform(wrong, 0.0, 0.0, 0.0, 1.0);
            console.floor(wrong, 0.0, 0.0, 0.0, 10.0, 10);
            console.set_tile(wrong, 0, 0, 0, 0);
            console.set_tile(1, 0, 0, if wrong == 256 { 1024 } else { wrong }, 0);
            console.set_tile(1, 0, 0, 0, wrong);
            assert_eq!((console.plane_tiles(wrong, 1, 1, 8), console.tile(wrong, 0, 0), console.show_map(wrong, b"x")), (0, -1, -1));
            assert!(!console.set_map(wrong, &[0; 8]) && !console.set_map(1, &[0, 4, 0, 0, 0, 0, 0, 0]));
            assert_eq!((console.button(wrong), console.button_pressed(wrong), console.button_name(wrong), console.mouse(wrong)), (0, 0, "", 0));
            console.sprite(if wrong == 256 { 1024 } else { wrong }, 0, 0, 0);
            console.sprite(0, 0, 0, wrong);
            console.turned_sprite(0, 0, 0, wrong, 0.0, 1.0);
            console.sprite_full(0, 0, 0, 0, 3, 0.0, 1.0, wrong, 0, 0, -1);
            console.sprite_full(0, 0, 0, 0, 3, 0.0, 1.0, 0, 0, 0, wrong);
            // Every mistake is named, and the limit of the different messages is not reached by one value.
            assert!(console.warned.len() > 25 && console.warned.iter().all(|text| text.contains("does not exist") || text.contains("do not exist") || text.contains("is not a color") || text.contains("whole number")), "{:?}", console.warned);
            console.warned.clear();
        }
        console.last_error.clear();
        console.take_work();
        assert!(state::encode(1, &console, &[]) == before);
    }

    #[test]
    fn buttons_that_do_not_exist_are_never_held() {
        let mut console = Console::new();
        console.begin_frame(u64::MAX);
        let held: Vec<i32> = (-20..100).filter(|button| console.button(*button) == 1).collect();
        let real: Vec<i32> = (0..4).flat_map(|player| (0..if player == 0 { 14 } else { 12 }).map(move |button| player * 16 + button)).collect();
        assert_eq!(held, real);
        // The whole cross only has a name.
        assert_eq!((console.button_name(14), console.button_name(62), console.button_name(15), console.button_name(78)), ("D-PAD", "D-PAD", "", ""));
    }

    #[test]
    fn accented_letters_take_one_cell_with_the_accent_above() {
        let mut console = Console::new();
        console.text("éA".as_bytes(), 10, 10, 7);
        console.end_frame();
        let rows: Vec<String> = (8..16)
            .map(|y| (10..17).map(|x| if console.screen()[y * WIDTH + x] == 7 { '#' } else { '.' }).collect())
            .collect();
        assert_eq!(
            rows,
            ["..#....", ".#.....", ".....#.", ".#..#.#", "#.#.###", "##..#.#", ".##.#.#", "......."]
        );
        assert!(console.take_log().is_empty());
    }

    #[test]
    fn drawing_outside_the_screen_is_clipped() {
        let mut console = Console::new();
        assert!(console.load_image(0, 2, 2, &[7; 4]));
        console.rect(i32::MIN, i32::MIN, i32::MAX, i32::MAX, 7);
        console.rect(i32::MAX, i32::MAX, i32::MAX, i32::MAX, 7);
        console.sprite(0, i32::MAX, i32::MIN, 3);
        console.sprite(-1, 0, 0, 0);
        console.turned_sprite(0, i32::MAX, i32::MIN, 4, f32::NAN, f32::INFINITY);
        console.turned_sprite(0, i32::MIN, 0, 0, 45.0, 1e30);
        console.text("HELLO É".as_bytes(), i32::MAX, i32::MAX, 7);
        console.text("HELLO É".as_bytes(), i32::MIN, i32::MIN, 7);
        assert_eq!(count(&mut console, 7), 0);
        console.sprite(0, -1, -1, 0);
        assert_eq!(count(&mut console, 7), 1);
    }

    #[test]
    fn pixels_go_to_the_current_plane_and_images_come_back() {
        let mut console = Console::new();
        console.clear(9);
        assert!(console.draw_pixels(-1, 239, 2, 2, &[1, 0, 3, 4]));
        assert!(console.draw_pixels(i32::MIN, i32::MAX, 1, 1, &[5]));
        assert!(!console.draw_pixels(0, 0, 2, 2, &[1; 3]));
        console.draw_to(1);
        assert!(!console.draw_pixels(0, 0, 1, 1, &[1]));
        console.end_frame();
        // Transparent pixels replace what was there, unlike sprites.
        assert_eq!(console.screen()[239 * WIDTH..][..2], [0, 9]);
        console.load_image(7, 2, 3, &[8; 6]);
        assert_eq!((console.image_size(7), console.image_size(8), console.image_size(-1)), (2 | 3 << 16, 0, 0));
        assert_eq!(console.image_pixels(7), Some(&[8; 6][..]));
    }

    #[test]
    fn bad_images_are_refused() {
        let mut console = Console::new();
        assert!(!console.load_image(0, 2, 2, &[7; 3]));
        assert!(!console.load_image(1024, 1, 1, &[7]));
        assert!(!console.load_image(0, -1, -4, &[7; 4]));
    }

    #[test]
    fn pressed_is_only_true_on_the_first_frame() {
        let mut console = Console::new();
        console.begin_frame(1);
        assert_eq!((console.button(0), console.button_pressed(0)), (1, 1));
        console.begin_frame(1);
        assert_eq!((console.button(0), console.button_pressed(0)), (1, 0));
        console.begin_frame(1 << 16);
        assert_eq!((console.button(0), console.button(16), console.button_pressed(16)), (0, 1, 1));
        assert!(console.take_log().is_empty());
    }

    #[test]
    fn a_save_replaces_the_last_one_and_follows_states() {
        let mut console = Console::new();
        let files = Arc::new(sprites_text::Files::from([(card::CARD.to_owned(), b"players=2".to_vec())]));
        console.insert_cartridge(files.clone());
        assert!(console.saved().is_none() && console.new_save().is_none());
        assert_eq!((console.save(b"one"), console.save(b"")), (0, 0));
        assert_eq!(console.new_save(), Some(&b""[..]));
        assert_eq!(console.new_save(), None);
        assert_eq!(console.save(&[0; MAX_SAVE + 1]), -1);
        assert_eq!(console.last_error, "save: 65537 bytes, the limit is 65536");
        console.save(b"two");
        let file = state::encode(1, &console, &[]);
        let mut again = state::decode(1, &file, &files).unwrap().console;
        assert_eq!(again.saved(), Some(&b"two"[..]));
        again.button(16);
        again.button(32);
        assert_eq!(again.take_log(), "warning: button: player 3 has no gamepad, cart.txt says players=2\n");
        for frame in 0..40u8 {
            again.save(&[frame]);
            again.end_frame();
        }
        assert!(again.take_log().contains("save: called on every frame"));
    }

    #[test]
    fn priorities_order_planes_and_sprites() {
        let mut console = Console::new();
        for color in 1..=9 {
            assert!(console.load_image(i32::from(color), 8, 8, &[color; 64]));
        }
        console.clear(9);
        for plane in 1..4 {
            assert_eq!(console.plane_tiles(plane, 1, 1, 8), 1);
            console.set_tile(plane, 0, 0, plane, 0);
        }
        console.turned_sprite(5, 0, 0, 1, 0.0, 1.0);
        assert_eq!(count(&mut console, 3), PIXELS);
        console.plane_off(3);
        console.plane_off(2);
        console.turned_sprite(5, 0, 0, 1, 0.0, 1.0);
        console.turned_sprite(6, 0, 0, 0, 0.0, 1.0);
        assert_eq!(count(&mut console, 5), 64);
        console.draw_to(4);
        console.rect(0, 0, 4, 4, 8);
        console.sprite(7, 0, 0, 0);
        assert_eq!(count(&mut console, 7), 64 - 16);
    }

    #[test]
    fn planes_scroll_flip_and_repeat() {
        let mut console = Console::new();
        let image: Vec<u8> = (0..64).map(|i| (i % 8 + 1) as u8).collect();
        console.load_image(0, 8, 8, &image);
        console.plane_tiles(1, 2, 1, 8);
        console.set_map(1, &[0, 0, 0xff, 0xff]);
        assert_eq!((console.tile(1, 0, 0), console.tile(1, 1, 0), console.tile(1, 9, 0)), (0, -1, -1));
        console.end_frame();
        assert_eq!(console.screen()[..17], [1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
        console.scroll(1, -1, 1000);
        console.scroll_line(1, 1, 3);
        console.end_frame();
        assert_eq!(console.screen()[..4], [0, 1, 2, 3]);
        assert_eq!(console.screen()[WIDTH..WIDTH + 3], [3, 4, 5]);
        console.set_tile(1, 0, 0, 0, 1);
        console.scroll(1, 0, 0);
        console.end_frame();
        assert_eq!(console.screen()[..3], [8, 7, 6]);
    }

    #[test]
    fn cameras_turn_clockwise() {
        let mut console = Console::new();
        console.load_image(0, 8, 8, &[7; 64]);
        console.plane_tiles(1, 64, 64, 8);
        // A tile to the right of the camera, which looks to the right: it is up.
        console.set_tile(1, 40, 32, 0, 0);
        console.transform(1, 260.0, 260.0, 90.0, 1.0);
        console.end_frame();
        let at = |c: &Console, x: usize, y: usize| c.screen()[y * WIDTH + x];
        assert_eq!((at(&console, 160, 120 - 64), at(&console, 160 + 64, 120)), (7, 0));
        // Same tile on the floor, 64 pixels ahead: line = horizon + height * 160 / distance.
        console.floor(1, 260.0, 260.0, 90.0, 40.0, 80);
        console.end_frame();
        assert_eq!((at(&console, 160, 180), at(&console, 160, 80)), (7, 0));
        // A sprite turned by 90 degrees has its right side down.
        console.plane_off(1);
        console.load_image(1, 8, 8, &(0..64).map(|i| if i % 8 == 7 { 9 } else { 0 }).collect::<Vec<u8>>());
        console.turned_sprite(1, 100, 100, 3, 90.0, 1.0);
        console.end_frame();
        assert_eq!((at(&console, 103, 107), at(&console, 107, 103)), (9, 0));
    }

    #[test]
    fn messages_need_debug_in_the_card() {
        let written = |card: Option<&str>| {
            let mut console = Console::new();
            if let Some(text) = card {
                console.insert_cartridge(std::sync::Arc::new([(card::CARD.to_owned(), text.as_bytes().to_vec())].into()));
            }
            console.log(b"secret");
            console.log(b"secret");
            console.take_log()
        };
        // Without a card, the cartridge is a trial of the console itself.
        assert_eq!(written(None), "secret\nsecret\n");
        assert_eq!(written(Some("debug=yes")), "secret\nsecret\n");
        for card in ["title=x", "debug=no"] {
            let log = written(Some(card));
            assert!(!log.contains("secret") && log.contains("cart.txt needs the line debug=yes") && log.lines().count() == 1, "{log}");
        }
    }

    #[test]
    fn identity_transform_matches_scrolling() {
        let mut console = Console::new();
        let image: Vec<u8> = (0..256).map(|i| (i % 251 + 1) as u8).collect();
        console.load_image(0, 16, 16, &image);
        console.plane_tiles(1, 4, 4, 16);
        console.set_tile(1, 2, 1, 0, 0);
        console.scroll(1, 13, 7);
        console.end_frame();
        let scrolled = console.screen().to_vec();
        console.transform(1, 173.0, 127.0, 0.0, 1.0);
        console.end_frame();
        assert!(console.screen() == scrolled);
        console.floor(1, f32::NAN, 1e30, 45.0, -5.0, i32::MIN);
        console.transform(1, 0.0, 0.0, 1e30, 0.0);
        console.end_frame();
    }
}
