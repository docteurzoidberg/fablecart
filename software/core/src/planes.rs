//! Planes: four scrolling planes and a fixed window plane, back to front.
//! Color 0 is transparent everywhere. Tile maps and bitmaps repeat endlessly.

use crate::{HEIGHT, Image, MAX_IMAGES, PIXELS, WIDTH, pictures::Table, state::Reader};

/// Planes 0 to 3 scroll. Plane 4 is the window: always fixed, on top.
pub const PLANES: usize = 5;
pub const WINDOW: usize = 4;
const MAX_CELLS: usize = 256 * 256;
const FLIP_X: u16 = 1 << 14;
const FLIP_Y: u16 = 1 << 15;
const IMAGE_MASK: u16 = FLIP_X - 1;
const ONE: f64 = 65536.0;

/// How one screen line reads the plane, in 1/65536 of a pixel.
#[derive(Clone, Copy, Default)]
struct Line {
    visible: bool,
    u: i64,
    v: i64,
    du: i64,
    dv: i64,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Off,
    Bitmap,
    Tiles { columns: usize, rows: usize, size: usize },
}

/// What drawing a plane depends on.
#[derive(Clone, Copy)]
pub enum Shape {
    Off,
    Bitmap,
    Tiles { size: usize },
    /// `lines` are those that show something.
    Turned { lines: usize },
}

#[derive(Clone)]
pub struct Plane {
    kind: Kind,
    bitmap: Vec<u8>,
    /// Image number plus one, and flip bits. 0 is an empty cell.
    cells: Vec<u16>,
    scroll: (i32, i32),
    /// Extra horizontal offset of each line, or empty.
    offsets: Vec<i32>,
    /// Rotation, zoom or perspective. Replaces scrolling when not empty.
    lines: Vec<Line>,
    /// Replaces the colors of the whole plane.
    colors: Option<Table>,
}

impl Plane {
    pub fn new(bitmap: bool) -> Self {
        let mut plane = Self { kind: Kind::Off, bitmap: vec![], cells: vec![], scroll: (0, 0), offsets: vec![], lines: vec![], colors: None };
        if bitmap {
            plane.set_bitmap();
        }
        plane
    }

    pub fn set_off(&mut self) {
        // The memory is kept for the next use: asking the system for it takes ten times longer than filling it.
        let (mut bitmap, mut cells) = (std::mem::take(&mut self.bitmap), std::mem::take(&mut self.cells));
        bitmap.clear();
        cells.clear();
        *self = Self { bitmap, cells, ..Self::new(false) };
    }

    pub fn set_bitmap(&mut self) {
        self.set_off();
        self.kind = Kind::Bitmap;
        self.bitmap.resize(PIXELS, 0);
    }

    pub fn set_tiles(&mut self, columns: i32, rows: i32, size: i32) -> bool {
        let valid = (1..=256).contains(&columns) && (1..=256).contains(&rows) && (size == 8 || size == 16);
        if valid {
            self.set_off();
            let (columns, rows, size) = (columns as usize, rows as usize, size as usize);
            self.kind = Kind::Tiles { columns, rows, size };
            self.cells.resize(columns * rows, 0);
        }
        valid
    }

    /// Pixels to draw on, when the plane is a bitmap.
    pub fn pixels(&mut self) -> Option<&mut [u8]> {
        (self.kind == Kind::Bitmap).then_some(&mut self.bitmap)
    }

    fn cell(&mut self, column: i32, row: i32) -> Option<&mut u16> {
        let Kind::Tiles { columns, rows, .. } = self.kind else { return None };
        let inside = (0..columns as i32).contains(&column) && (0..rows as i32).contains(&row);
        if inside { self.cells.get_mut(row as usize * columns + column as usize) } else { None }
    }

    /// `image` is -1 for an empty cell. Flags: 1 flips horizontally, 2 vertically.
    pub fn set_tile(&mut self, column: i32, row: i32, image: i32, flags: i32) {
        if let Some(cell) = self.cell(column, row) {
            *cell = encode_cell(image, flags);
        }
    }

    /// Image of a cell, or -1 when it is empty or outside of the map.
    pub fn tile(&mut self, column: i32, row: i32) -> i32 {
        self.cell(column, row).map_or(-1, |cell| i32::from(*cell & IMAGE_MASK) - 1)
    }

    /// Fills the map from little-endian 16-bit image numbers; 0xffff is empty.
    pub fn set_map(&mut self, bytes: &[u8]) -> bool {
        let valid = matches!(self.kind, Kind::Tiles { .. }) && bytes.len() == self.cells.len() * 2;
        if valid {
            for (cell, value) in self.cells.iter_mut().zip(bytes.as_chunks::<2>().0) {
                *cell = encode_cell(i32::from(i16::from_le_bytes(*value)), 0);
            }
        }
        valid
    }

    /// Scrolls the plane, and cancels rotation, zoom and perspective.
    pub fn scroll(&mut self, x: i32, y: i32) {
        self.scroll = (x, y);
        self.lines.clear();
    }

    pub fn set_colors(&mut self, colors: Option<Table>) {
        self.colors = colors;
    }

    /// Entry 0 of a list is always 0: transparent pixels stay transparent.
    #[inline]
    fn shown(&self, color: u8) -> u8 {
        self.colors.as_ref().map_or(color, |table| table[usize::from(color)])
    }

    pub fn scroll_line(&mut self, line: i32, offset: i32) {
        if (0..HEIGHT as i32).contains(&line) {
            self.offsets.resize(HEIGHT, 0);
            self.offsets[line as usize] = offset;
        }
    }

    /// Shows the point (x, y) of the plane at the center of the screen. The angle is the
    /// one of the camera, as in `floor`: 90 has the right side of the map up.
    pub fn transform(&mut self, x: f32, y: f32, angle: f32, zoom: f32) {
        let [x, y, angle, zoom] = [x, y, angle, zoom].map(finite);
        let scale = 1.0 / zoom.clamp(1.0 / 64.0, 64.0);
        let (sin, cos) = rotation(angle);
        let (du, dv) = (cos * scale, sin * scale);
        self.lines = (0..HEIGHT)
            .map(|line| {
                let down = line as f64 - (HEIGHT / 2) as f64;
                Line::new(x - 160.0 * du - down * dv, y - 160.0 * dv + down * du, du, dv)
            })
            .collect();
    }

    /// Shows the plane as a floor, seen by a camera at (x, y) looking towards `angle`
    /// (0 is up on the map, degrees clockwise). Nothing is drawn above the horizon.
    pub fn floor(&mut self, x: f32, y: f32, angle: f32, height: f32, horizon: i32) {
        let [x, y, angle, height] = [x, y, angle, height].map(finite);
        let (sin, cos) = rotation(angle);
        self.lines = (0..HEIGHT as i32)
            .map(|line| {
                if line <= horizon {
                    return Line::default();
                }
                let scale = height.clamp(1.0, 1024.0) / f64::from(line.saturating_sub(horizon));
                let distance = scale * 160.0;
                let (du, dv) = (cos * scale, sin * scale);
                Line::new(x + sin * distance - 160.0 * du, y - cos * distance - 160.0 * dv, du, dv)
            })
            .collect();
    }

    pub fn shape(&self, fixed: bool) -> Shape {
        match self.kind {
            Kind::Off => Shape::Off,
            _ if !fixed && !self.lines.is_empty() => Shape::Turned { lines: self.lines.iter().filter(|line| line.visible).count() },
            Kind::Bitmap => Shape::Bitmap,
            Kind::Tiles { size, .. } => Shape::Tiles { size },
        }
    }

    pub fn draw(&self, images: &[Image], fixed: bool, screen: &mut [u8]) {
        let (width, height) = match self.kind {
            Kind::Off => return,
            Kind::Bitmap => (WIDTH, HEIGHT),
            Kind::Tiles { columns, rows, size } => (columns * size, rows * size),
        };
        for (y, row) in screen.chunks_exact_mut(WIDTH).enumerate() {
            if !fixed && !self.lines.is_empty() {
                self.draw_free_line(images, width, height, self.lines[y], row);
                continue;
            }
            let (scroll_x, scroll_y) = if fixed { (0, 0) } else { self.scroll };
            let offset = if fixed { 0 } else { self.offsets.get(y).copied().unwrap_or(0) };
            let u = (i64::from(scroll_x) + i64::from(offset)).rem_euclid(width as i64) as usize;
            let v = (i64::from(scroll_y) + y as i64).rem_euclid(height as i64) as usize;
            self.draw_straight_line(images, width, u, v, row);
        }
    }

    /// Fast path: whole spans of a tile or of the bitmap.
    fn draw_straight_line(&self, images: &[Image], width: usize, mut u: usize, v: usize, row: &mut [u8]) {
        let mut x = 0;
        while x < WIDTH {
            let span = match self.kind {
                Kind::Tiles { columns, size, .. } => {
                    let span = (size - u % size).min(WIDTH - x);
                    let cell = self.cells[v / size * columns + u / size];
                    if cell != 0 {
                        for i in 0..span {
                            put(&mut row[x + i], self.shown(tile_pixel(images, cell, size, (u + i) % size, v % size)));
                        }
                    }
                    span
                }
                _ => {
                    let span = (width - u).min(WIDTH - x);
                    let source = &self.bitmap[v * WIDTH + u..][..span];
                    for (pixel, &color) in row[x..x + span].iter_mut().zip(source) {
                        put(pixel, self.shown(color));
                    }
                    span
                }
            };
            x += span;
            u += span;
            if u >= width {
                u = 0;
            }
        }
    }

    fn draw_free_line(&self, images: &[Image], width: usize, height: usize, line: Line, row: &mut [u8]) {
        if !line.visible {
            return;
        }
        let (w, h) = ((width as i64) << 16, (height as i64) << 16);
        let (mut u, mut v) = (line.u.rem_euclid(w), line.v.rem_euclid(h));
        let (du, dv) = (line.du.rem_euclid(w), line.dv.rem_euclid(h));
        for pixel in row {
            let (x, y) = ((u >> 16) as usize, (v >> 16) as usize);
            let color = match self.kind {
                Kind::Tiles { columns, size, .. } => {
                    let cell = self.cells[y / size * columns + x / size];
                    if cell == 0 { 0 } else { tile_pixel(images, cell, size, x % size, y % size) }
                }
                _ => self.bitmap[y * WIDTH + x],
            };
            put(pixel, self.shown(color));
            u += du;
            if u >= w {
                u -= w;
            }
            v += dv;
            if v >= h {
                v -= h;
            }
        }
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        let (kind, columns, rows, size) = match self.kind {
            Kind::Off => (0, 0, 0, 0),
            Kind::Bitmap => (1, 0, 0, 0),
            Kind::Tiles { columns, rows, size } => (2, columns, rows, size),
        };
        for value in [kind, columns, rows, size, self.offsets.len(), self.lines.len()] {
            out.extend((value as u32).to_le_bytes());
        }
        out.extend(&self.bitmap);
        out.extend(self.cells.iter().flat_map(|c| c.to_le_bytes()));
        out.extend(self.scroll.0.to_le_bytes());
        out.extend(self.scroll.1.to_le_bytes());
        out.extend(self.offsets.iter().flat_map(|o| o.to_le_bytes()));
        for line in &self.lines {
            for value in [i64::from(line.visible), line.u, line.v, line.du, line.dv] {
                out.extend(value.to_le_bytes());
            }
        }
        out.push(u8::from(self.colors.is_some()));
        out.extend(self.colors.iter().flat_map(|table| table.iter()));
    }

    pub fn read(reader: &mut Reader<'_>) -> Option<Self> {
        let mut header = [0; 6];
        for value in &mut header {
            *value = reader.u32()?;
        }
        let [kind, columns, rows, size, offsets, lines] = header;
        let mut plane = Self::new(false);
        match kind {
            0 => {}
            1 => {
                plane.set_bitmap();
                plane.bitmap.copy_from_slice(reader.take(PIXELS)?);
            }
            2 if plane.set_tiles(columns as i32, rows as i32, size as i32) => {
                let bytes = reader.take(plane.cells.len() * 2)?;
                for (cell, value) in plane.cells.iter_mut().zip(bytes.as_chunks::<2>().0) {
                    *cell = u16::from_le_bytes(*value);
                }
            }
            _ => return None,
        }
        plane.scroll = (reader.u32()? as i32, reader.u32()? as i32);
        let optional = |count: u32| count == 0 || count == HEIGHT as u32;
        if !optional(offsets) || !optional(lines) {
            return None;
        }
        for _ in 0..offsets {
            plane.offsets.push(reader.u32()? as i32);
        }
        for _ in 0..lines {
            let mut values = [0; 5];
            for value in &mut values {
                *value = reader.u64()? as i64;
            }
            let [visible, u, v, du, dv] = values;
            plane.lines.push(Line { visible: visible != 0, u, v, du, dv });
        }
        if reader.take(1)? != [0] {
            let table: [u8; 256] = reader.take(256)?.try_into().ok()?;
            plane.colors = Some(table.into());
        }
        Some(plane)
    }
}

const _: () = assert!(MAX_IMAGES < IMAGE_MASK as usize && MAX_CELLS == 65536);

impl Line {
    fn new(u: f64, v: f64, du: f64, dv: f64) -> Self {
        let fixed = |value: f64| (value * ONE) as i64;
        Self { visible: true, u: fixed(u), v: fixed(v), du: fixed(du), dv: fixed(dv) }
    }
}

fn encode_cell(image: i32, flags: i32) -> u16 {
    if !(0..MAX_IMAGES as i32).contains(&image) {
        return 0;
    }
    let flip = |bit: i32, mask: u16| if flags & bit != 0 { mask } else { 0 };
    (image as u16 + 1) | flip(1, FLIP_X) | flip(2, FLIP_Y)
}

/// Tiles smaller than the cell leave the rest of it transparent.
#[inline]
fn tile_pixel(images: &[Image], cell: u16, size: usize, x: usize, y: usize) -> u8 {
    let image = &images[(cell & IMAGE_MASK) as usize - 1];
    let x = if cell & FLIP_X != 0 { size - 1 - x } else { x };
    let y = if cell & FLIP_Y != 0 { size - 1 - y } else { y };
    if x < image.width && y < image.height { image.pixels[y * image.width + x] } else { 0 }
}

#[inline]
fn put(pixel: &mut u8, color: u8) {
    if color != 0 {
        *pixel = color;
    }
}

/// Sine and cosine of an angle in degrees. `libm` gives the same bits on every platform.
pub fn rotation(angle: f64) -> (f64, f64) {
    let radians = angle * core::f64::consts::PI / 180.0;
    (libm::sin(radians), libm::cos(radians))
}

pub fn finite(value: f32) -> f64 {
    if value.is_finite() { f64::from(value.clamp(-1e6, 1e6)) } else { 0.0 }
}
