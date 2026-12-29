//! Platform independent console core: the same code runs in the browser
//! (compiled to WebAssembly) and in the native headless host.

pub mod font;
mod input;
mod loader;
mod planes;
mod sections;
mod sound;
pub mod state;
#[cfg(target_arch = "wasm32")]
mod web;

pub use input::{InputScript, button_bit};
pub use loader::{MAX_MEMORY_PAGES, Prepared, STATE_GLOBAL, prepare};
pub use sound::{BLOCK, MAX_SAMPLES, MAX_SOUND_BYTES, Sound, SoundEvent, VOICES, note_name};
pub use sections::{RESOURCE_PREFIX, resources};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 240;
pub const PIXELS: usize = WIDTH * HEIGHT;
/// Largest block a cartridge may hand over in one call.
pub const MAX_TRANSFER: usize = 128 * 1024;
/// Largest sound file: more than a full sound memory, in stereo and 24 bits.
pub const MAX_SOUND_FILE: usize = 8 * 1024 * 1024;
pub const MAX_IMAGES: usize = 1024;
/// Sprites shown in one frame. The next ones are ignored.
pub const MAX_SPRITES: usize = 512;

use std::collections::HashSet;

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
}

pub struct Console {
    screen: Vec<u8>,
    palette: [u32; 256],
    images: Vec<Image>,
    planes: Vec<Plane>,
    sprites: Vec<Sprite>,
    /// Plane that receives `clear`, `rect` and `text`.
    target: usize,
    pub sound: sound::Sound,
    buttons: u32,
    previous_buttons: u32,
    frame: u32,
    random_state: u32,
    log: String,
    /// Why the last sound function failed.
    pub last_error: String,
    /// Mistakes that would otherwise only show as something missing. Each is logged once.
    warned: HashSet<String>,
    /// Values given by the game to `watch`, when the host wants them.
    pub watched: Option<Vec<(String, f64)>>,
    /// Sprites asked for in the last frame, for the reports.
    pub sprite_count: usize,
}

impl Default for Console {
    fn default() -> Self {
        Self::new()
    }
}

impl Console {
    pub fn new() -> Self {
        // Default palette: RGB 3-3-2, so every index is usable without setup.
        let mut palette = [0; 256];
        for (index, entry) in palette.iter_mut().enumerate() {
            let i = index as u32;
            let (r, g, b) = ((i >> 5) & 7, (i >> 2) & 7, i & 3);
            *entry = ((r * 255 / 7) << 16) | ((g * 255 / 7) << 8) | (b * 255 / 3);
        }
        Self {
            screen: vec![0; PIXELS],
            palette,
            images: vec![Image::default(); MAX_IMAGES],
            planes: (0..PLANES).map(|p| Plane::new(p == 0 || p == WINDOW)).collect(),
            sprites: Vec::new(),
            target: 0,
            sound: sound::Sound::new(),
            buttons: 0,
            previous_buttons: 0,
            frame: 0,
            random_state: 0x2545_f491,
            log: String::new(),
            last_error: String::new(),
            warned: HashSet::new(),
            watched: None,
            sprite_count: 0,
        }
    }

    // ---- host side ------------------------------------------------------

    /// Latches the buttons for the frame about to run.
    pub fn begin_frame(&mut self, buttons: u32) {
        self.previous_buttons = self.buttons;
        self.buttons = buttons;
        self.target = 0;
    }

    /// Builds the picture: each plane, then the sprites of the same priority.
    pub fn end_frame(&mut self) {
        self.screen.fill(0);
        for (priority, plane) in self.planes.iter().enumerate() {
            plane.draw(&self.images, priority == WINDOW, &mut self.screen);
            for sprite in self.sprites.iter().filter(|s| s.priority == priority) {
                draw_sprite(&mut self.screen, &self.images[sprite.image], sprite);
            }
        }
        let missing: Vec<usize> = self.sprites.iter().map(|s| s.image).filter(|i| self.images[*i].width == 0).collect();
        for image in missing {
            self.warn(&format!("sprite: image {image} was never loaded"));
        }
        self.sprite_count = self.sprites.len();
        self.sprites.clear();
        self.sound.render();
        self.frame = self.frame.wrapping_add(1);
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
        for value in [self.buttons, self.previous_buttons, self.frame, self.random_state] {
            out.extend(value.to_le_bytes());
        }
        for image in &self.images {
            out.extend((image.width as u32).to_le_bytes());
            out.extend((image.height as u32).to_le_bytes());
            out.extend(&image.pixels);
        }
        for plane in &self.planes {
            plane.write(&mut out);
        }
        self.sound.write(&mut out);
        out
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mut reader = state::Reader(bytes);
        let mut console = Self::new();
        console.screen.copy_from_slice(reader.take(PIXELS)?);
        for color in &mut console.palette {
            *color = reader.u32()?;
        }
        console.buttons = reader.u32()?;
        console.previous_buttons = reader.u32()?;
        console.frame = reader.u32()?;
        console.random_state = reader.u32()?;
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
        console.sound = sound::Sound::read(&mut reader)?;
        reader.0.is_empty().then_some(console)
    }

    /// Different mistakes are few: the limit is for messages that hold changing numbers.
    fn warn(&mut self, message: &str) {
        if self.warned.len() < 50 && self.warned.insert(message.to_owned()) {
            self.log(format!("warning: {message}").as_bytes());
        }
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
        std::mem::take(&mut self.log)
    }

    // ---- cartridge side (the ABI) ----------------------------------------

    pub fn clear(&mut self, color: i32) {
        if let Some(pixels) = self.canvas("clear") {
            pixels.fill(color as u8);
        }
    }

    pub fn set_color(&mut self, index: i32, rgb: i32) {
        self.palette[index as u8 as usize] = rgb as u32 & 0xff_ffff;
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: i32) {
        let Some(pixels) = self.canvas("rect") else { return };
        let (x0, x1) = clip(x, w, WIDTH);
        let (y0, y1) = clip(y, h, HEIGHT);
        for row in y0..y1 {
            pixels[row * WIDTH + x0..row * WIDTH + x1].fill(color as u8);
        }
    }

    /// Returns false when the arguments do not describe a valid image.
    pub fn load_image(&mut self, id: i32, w: i32, h: i32, pixels: &[u8]) -> bool {
        let valid = (0..MAX_IMAGES as i32).contains(&id)
            && (1..=256).contains(&w)
            && (1..=256).contains(&h)
            && pixels.len() == (w * h) as usize;
        if valid {
            self.images[id as usize] = Image {
                width: w as usize,
                height: h as usize,
                pixels: pixels.to_vec(),
            };
        }
        valid
    }

    /// Width of an image in the low 16 bits, height in the high ones. 0 when there is none.
    pub fn image_size(&self, image: i32) -> i32 {
        self.image(image).map_or(0, |i| (i.width | i.height << 16) as i32)
    }

    pub fn image_pixels(&self, image: i32) -> Option<&[u8]> {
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
        for (row, line) in pixels.chunks_exact(w as usize).enumerate() {
            if let Some(row) = visible(y, row, HEIGHT)
                && x0 < x1
            {
                let from = (x0 as i32 - x) as usize;
                target[row * WIDTH + x0..row * WIDTH + x1].copy_from_slice(&line[from..from + x1 - x0]);
            }
        }
        true
    }

    /// Shows an image in front of the scrolling planes, behind the window.
    /// Flag 1 flips horizontally, 2 vertically.
    pub fn sprite(&mut self, image: i32, x: i32, y: i32, flags: i32) {
        self.sprite_ex(image, x, y, flags, 3, 0.0, 1.0);
    }

    /// `priority` is the plane just behind the sprite. Rotation (degrees, clockwise)
    /// and zoom keep the center of the image in place.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite_ex(&mut self, image: i32, x: i32, y: i32, flags: i32, priority: i32, angle: f32, zoom: f32) {
        if !(0..MAX_IMAGES as i32).contains(&image) {
            self.warn(&format!("sprite: image {image} does not exist, use 0 to {}", MAX_IMAGES - 1));
        } else if self.sprites.len() == MAX_SPRITES {
            self.warn(&format!("sprite: only the first {MAX_SPRITES} of a frame are shown"));
        } else {
            self.sprites.push(Sprite {
                image: image as usize,
                x,
                y,
                flags,
                priority: priority.clamp(0, WINDOW as i32) as usize,
                angle: planes::finite(angle),
                zoom: planes::finite(zoom).clamp(0.0, 64.0),
            });
        }
    }

    /// Selects the bitmap plane that receives `clear`, `rect` and `text`.
    /// Every frame starts with plane 0.
    pub fn draw_to(&mut self, plane: i32) {
        self.target = plane.clamp(0, WINDOW as i32) as usize;
    }

    fn plane(&mut self, plane: i32) -> &mut Plane {
        &mut self.planes[plane.clamp(0, WINDOW as i32) as usize]
    }

    pub fn plane_off(&mut self, plane: i32) {
        self.plane(plane).set_off();
    }

    pub fn plane_bitmap(&mut self, plane: i32) {
        self.plane(plane).set_bitmap();
    }

    pub fn plane_tiles(&mut self, plane: i32, columns: i32, rows: i32, size: i32) -> i32 {
        i32::from(self.plane(plane).set_tiles(columns, rows, size))
    }

    pub fn set_tile(&mut self, plane: i32, column: i32, row: i32, image: i32, flags: i32) {
        self.plane(plane).set_tile(column, row, image, flags);
    }

    pub fn tile(&mut self, plane: i32, column: i32, row: i32) -> i32 {
        self.plane(plane).tile(column, row)
    }

    pub fn set_map(&mut self, plane: i32, cells: &[u8]) -> bool {
        self.plane(plane).set_map(cells)
    }

    pub fn scroll(&mut self, plane: i32, x: i32, y: i32) {
        self.plane(plane).scroll(x, y);
    }

    pub fn scroll_line(&mut self, plane: i32, line: i32, offset: i32) {
        self.plane(plane).scroll_line(line, offset);
    }

    pub fn transform(&mut self, plane: i32, x: f32, y: f32, angle: f32, zoom: f32) {
        self.plane(plane).transform(x, y, angle, zoom);
    }

    pub fn floor(&mut self, plane: i32, x: f32, y: f32, angle: f32, height: f32, horizon: i32) {
        self.plane(plane).floor(x, y, angle, height, horizon);
    }

    /// `bytes` is UTF-8. Line `y` is the top of the capitals: accents go above it.
    pub fn text(&mut self, bytes: &[u8], x: i32, y: i32, color: i32) {
        let message = String::from_utf8_lossy(bytes);
        if let Some(missing) = message.chars().find(|c| font::glyph(*c).is_none()) {
            self.warn(&format!("text \"{message}\": the font has no character {missing:?}"));
        }
        let Some(pixels) = self.canvas("text") else { return };
        let top = y.saturating_sub(font::ABOVE as i32);
        for (position, character) in message.chars().enumerate() {
            let left = x.saturating_add((position * font::ADVANCE) as i32);
            for (row, bits) in font::glyph(character).unwrap_or(font::MISSING).into_iter().enumerate() {
                for column in 0..font::WIDTH {
                    if bits & (0b100 >> column) != 0
                        && let (Some(px), Some(py)) =
                            (visible(left, column, WIDTH), visible(top, row, HEIGHT))
                    {
                        pixels[py * WIDTH + px] = color as u8;
                    }
                }
            }
        }
    }

    pub fn button(&self, button: i32) -> i32 {
        i32::from(self.buttons & button_mask(button) != 0)
    }

    /// True only on the frame where the button goes down.
    pub fn button_pressed(&self, button: i32) -> i32 {
        i32::from(self.buttons & !self.previous_buttons & button_mask(button) != 0)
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
        if let Some(watched) = &mut self.watched {
            watched.push((String::from_utf8_lossy(name).into_owned(), value));
        }
    }

    pub fn log(&mut self, bytes: &[u8]) {
        self.log.push_str(&String::from_utf8_lossy(bytes));
        self.log.push('\n');
    }
}

fn fnv(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn draw_sprite(screen: &mut [u8], image: &Image, sprite: &Sprite) {
    let (w, h) = (image.width, image.height);
    if w == 0 {
        return;
    }
    let read = |x: usize, y: usize| {
        let x = if sprite.flags & 1 != 0 { w - 1 - x } else { x };
        let y = if sprite.flags & 2 != 0 { h - 1 - y } else { y };
        image.pixels[y * w + x]
    };
    if sprite.angle == 0.0 && sprite.zoom == 1.0 {
        for sy in 0..h {
            let Some(row) = visible(sprite.y, sy, HEIGHT) else { continue };
            for sx in 0..w {
                let Some(column) = visible(sprite.x, sx, WIDTH) else { continue };
                let color = read(sx, sy);
                if color != 0 {
                    screen[row * WIDTH + column] = color;
                }
            }
        }
        return;
    }
    if sprite.zoom < 1.0 / 64.0 {
        return;
    }
    // Every screen pixel around the center looks up its source pixel.
    let (sin, cos) = planes::rotation(sprite.angle);
    let (half_w, half_h) = (w as f64 / 2.0, h as f64 / 2.0);
    let (center_x, center_y) = (f64::from(sprite.x) + half_w, f64::from(sprite.y) + half_h);
    let reach_x = (cos.abs() * half_w + sin.abs() * half_h) * sprite.zoom;
    let reach_y = (sin.abs() * half_w + cos.abs() * half_h) * sprite.zoom;
    let range = |center: f64, reach: f64, limit: usize| {
        let clamp = |v: f64| v.clamp(0.0, limit as f64) as usize;
        clamp(center - reach)..clamp(center + reach + 1.0)
    };
    for row in range(center_y, reach_y, HEIGHT) {
        for column in range(center_x, reach_x, WIDTH) {
            let dx = (column as f64 + 0.5 - center_x) / sprite.zoom;
            let dy = (row as f64 + 0.5 - center_y) / sprite.zoom;
            let (sx, sy) = (dx * cos + dy * sin + half_w, dy * cos - dx * sin + half_h);
            if sx >= 0.0 && sy >= 0.0 && sx < w as f64 && sy < h as f64 {
                let color = read(sx as usize, sy as usize);
                if color != 0 {
                    screen[row * WIDTH + column] = color;
                }
            }
        }
    }
}

fn button_mask(button: i32) -> u32 {
    u32::try_from(button).ok().and_then(|b| 1u32.checked_shl(b)).unwrap_or(0)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn count(console: &mut Console, color: u8) -> usize {
        console.end_frame();
        console.screen().iter().filter(|&&p| p == color).count()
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
        console.sprite_ex(0, i32::MAX, i32::MIN, 0, 99, f32::NAN, f32::INFINITY);
        console.sprite_ex(0, i32::MIN, 0, 0, -5, 45.0, 1e30);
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
        assert_eq!(console.button(-1) + console.button(99), 0);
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
        console.sprite_ex(5, 0, 0, 0, 1, 0.0, 1.0);
        assert_eq!(count(&mut console, 3), PIXELS);
        console.plane_off(3);
        console.plane_off(2);
        console.sprite_ex(5, 0, 0, 0, 1, 0.0, 1.0);
        console.sprite_ex(6, 0, 0, 0, 0, 0.0, 1.0);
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
        console.sprite_ex(1, 100, 100, 0, 3, 90.0, 1.0);
        console.end_frame();
        assert_eq!((at(&console, 103, 107), at(&console, 107, 103)), (9, 0));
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
