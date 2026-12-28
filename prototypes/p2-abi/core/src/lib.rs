//! Platform independent console core: the same code runs in the browser
//! (compiled to WebAssembly) and in the native headless host.

mod font;
mod input;
mod loader;
mod sections;
pub mod state;
#[cfg(target_arch = "wasm32")]
mod web;

pub use input::{InputScript, button_bit};
pub use loader::{MAX_MEMORY_PAGES, Prepared, STATE_GLOBAL, prepare};
pub use sections::{RESOURCE_PREFIX, resources};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 240;
pub const PIXELS: usize = WIDTH * HEIGHT;
/// Largest block a cartridge may hand over in one call.
pub const MAX_TRANSFER: usize = 64 * 1024;
const MAX_SPRITES: usize = 256;

#[derive(Clone, Default)]
struct Sprite {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

pub struct Console {
    screen: Vec<u8>,
    palette: [u32; 256],
    sprites: Vec<Sprite>,
    buttons: u32,
    previous_buttons: u32,
    frame: u32,
    random_state: u32,
    log: String,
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
            sprites: vec![Sprite::default(); MAX_SPRITES],
            buttons: 0,
            previous_buttons: 0,
            frame: 0,
            random_state: 0x2545_f491,
            log: String::new(),
        }
    }

    // ---- host side ------------------------------------------------------

    /// Latches the buttons for the frame about to run.
    pub fn begin_frame(&mut self, buttons: u32) {
        self.previous_buttons = self.buttons;
        self.buttons = buttons;
    }

    pub fn end_frame(&mut self) {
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

    /// FNV-1a over the screen and the palette: identical frames, identical hash.
    pub fn frame_hash(&self) -> u64 {
        let palette = self.palette.iter().flat_map(|c| c.to_le_bytes());
        fnv(self.screen.iter().copied().chain(palette))
    }

    /// Everything a save state must keep. The pending log is not part of it.
    fn to_bytes(&self) -> Vec<u8> {
        let mut out = self.screen.clone();
        out.extend(self.palette.iter().flat_map(|c| c.to_le_bytes()));
        for value in [self.buttons, self.previous_buttons, self.frame, self.random_state] {
            out.extend(value.to_le_bytes());
        }
        for sprite in &self.sprites {
            out.extend((sprite.width as u32).to_le_bytes());
            out.extend((sprite.height as u32).to_le_bytes());
            out.extend(&sprite.pixels);
        }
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
        for sprite in &mut console.sprites {
            (sprite.width, sprite.height) = (reader.u32()? as usize, reader.u32()? as usize);
            if sprite.width > 256 || sprite.height > 256 {
                return None;
            }
            sprite.pixels = reader.take(sprite.width * sprite.height)?.to_vec();
        }
        reader.0.is_empty().then_some(console)
    }

    pub fn take_log(&mut self) -> String {
        std::mem::take(&mut self.log)
    }

    // ---- cartridge side (the ABI) ----------------------------------------

    pub fn clear(&mut self, color: i32) {
        self.screen.fill(color as u8);
    }

    pub fn set_color(&mut self, index: i32, rgb: i32) {
        self.palette[index as u8 as usize] = rgb as u32 & 0xff_ffff;
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: i32) {
        let (x0, x1) = clip(x, w, WIDTH);
        let (y0, y1) = clip(y, h, HEIGHT);
        for row in y0..y1 {
            self.screen[row * WIDTH + x0..row * WIDTH + x1].fill(color as u8);
        }
    }

    /// Returns false when the arguments do not describe a valid sprite.
    pub fn load_sprite(&mut self, id: i32, w: i32, h: i32, pixels: &[u8]) -> bool {
        let valid = (0..MAX_SPRITES as i32).contains(&id)
            && (1..=256).contains(&w)
            && (1..=256).contains(&h)
            && pixels.len() == (w * h) as usize;
        if valid {
            self.sprites[id as usize] = Sprite {
                width: w as usize,
                height: h as usize,
                pixels: pixels.to_vec(),
            };
        }
        valid
    }

    /// Draws a sprite. Color 0 is transparent. Flag 1 flips horizontally, 2 vertically.
    pub fn sprite(&mut self, id: i32, x: i32, y: i32, flags: i32) {
        let Some(sprite) = usize::try_from(id).ok().and_then(|id| self.sprites.get(id)) else {
            return;
        };
        for sy in 0..sprite.height {
            let Some(row) = visible(y, sy, HEIGHT) else { continue };
            let source_y = if flags & 2 != 0 { sprite.height - 1 - sy } else { sy };
            for sx in 0..sprite.width {
                let Some(column) = visible(x, sx, WIDTH) else { continue };
                let source_x = if flags & 1 != 0 { sprite.width - 1 - sx } else { sx };
                let color = sprite.pixels[source_y * sprite.width + source_x];
                if color != 0 {
                    self.screen[row * WIDTH + column] = color;
                }
            }
        }
    }

    pub fn text(&mut self, bytes: &[u8], x: i32, y: i32, color: i32) {
        for (position, &byte) in bytes.iter().enumerate() {
            let left = x.saturating_add((position * font::ADVANCE) as i32);
            for (row, bits) in font::glyph(byte).into_iter().enumerate() {
                for column in 0..font::WIDTH {
                    if bits & (0b100 >> column) != 0
                        && let (Some(px), Some(py)) =
                            (visible(left, column, WIDTH), visible(y, row, HEIGHT))
                    {
                        self.screen[py * WIDTH + px] = color as u8;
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

    #[test]
    fn drawing_outside_the_screen_is_clipped() {
        let mut console = Console::new();
        console.rect(i32::MIN, i32::MIN, i32::MAX, i32::MAX, 5);
        console.rect(i32::MAX, i32::MAX, i32::MAX, i32::MAX, 5);
        assert!(console.load_sprite(0, 2, 2, &[7; 4]));
        console.sprite(0, i32::MAX, i32::MIN, 3);
        console.sprite(-1, 0, 0, 0);
        console.text(b"HELLO", i32::MAX, i32::MAX, 5);
        assert!(console.screen().iter().all(|&p| p == 0));
        console.sprite(0, -1, -1, 0);
        assert_eq!(console.screen()[0], 7);
        assert_eq!(console.screen().iter().filter(|&&p| p == 7).count(), 1);
    }

    #[test]
    fn bad_sprites_are_refused() {
        let mut console = Console::new();
        assert!(!console.load_sprite(0, 2, 2, &[7; 3]));
        assert!(!console.load_sprite(256, 1, 1, &[7]));
        assert!(!console.load_sprite(0, -1, -4, &[7; 4]));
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
}
