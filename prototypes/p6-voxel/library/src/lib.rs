//! Voxel library, for landscapes and the objects that stand in them: one WebAssembly module, used by every language.
//!
//! Its functions only take and return numbers, because its memory is not the one of the
//! game. Larger data goes through the images of the console.

use cart_sdk::{copy_model, draw_pixels, log, read_image, set_color, texture};
use core::fmt::{self, Write};
use std::cell::RefCell;

const SIZE: usize = 256;
const WIDTH: usize = 320;
const HEIGHT: usize = 240;
/// Same projection as `floor` in the console: line = horizon + depth below the eye * FOCAL / distance.
const FOCAL: f32 = 160.0;
const MAX_DISTANCE: f32 = 400.0;
/// Closer than this, heights are smoothed between cells.
const SMOOTH: f32 = 48.0;
const SHADES: usize = 8;
/// Cubes at least this large on the screen, in pixels, show their edges.
const OUTLINED: f32 = 7.0;
/// Depths are kept in 1/128 of a cell. This one is behind everything.
const DEPTH_UNIT: f32 = 128.0;
const NOTHING: u16 = u16::MAX;
/// Models start to show this far from the eye.
const NEAREST: f32 = 0.5;
/// Longest side of a texture, and how many there can be. The console checks both.
const TEXTURE_SIDE: usize = 16;
const TEXTURES: usize = 15;
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

struct Camera {
    x: f32,
    y: f32,
    /// How far the map was moved to bring the camera near 0.
    moved: (f32, f32),
    z: f32,
    sin: f32,
    cos: f32,
    horizon: f32,
    distance: f32,
}

/// The faces of the cubes of one color, as they look from above: the sides are darkened when they are drawn.
#[derive(Clone, Copy)]
struct Texture {
    /// Pixels per side of a cube: a power of two.
    side: i32,
    /// Drawings in `around`, one below the other: that of the first cube, and that of the next ones.
    levels: i32,
    top: [u8; TEXTURE_SIDE * TEXTURE_SIDE],
    around: [u8; TEXTURE_SIDE * TEXTURE_SIDE * 2],
}

struct Engine {
    textures: [Texture; TEXTURES],
    /// Texture of each color of the map, counted from 1. 0 for none.
    textured: [u8; 256],
    heights: [u8; SIZE * SIZE],
    colors: [u8; SIZE * SIZE],
    scale: f32,
    /// Size of the cubes, in cells. 0 draws a smooth ground.
    block: i32,
    /// First palette entry of the invented landscape, or 0 with a map of the game.
    ramps: i32,
    picture: [u8; WIDTH * HEIGHT],
    /// Distance of each pixel of the picture, along the view.
    depths: [u16; WIDTH * HEIGHT],
    /// Cubes of the model being drawn: first of the 8 colors of their material, or 0.
    model: [u8; SIZE * SIZE],
    /// Mistakes already told, one bit each.
    told: u8,
    camera: Camera,
    found: (f32, f32, f32),
}

thread_local! {
    // Only zeros, so that these tables take no room in the file.
    static ENGINE: RefCell<Engine> = const {
        RefCell::new(Engine {
            textures: [Texture { side: 0, levels: 0, top: [0; TEXTURE_SIDE * TEXTURE_SIDE], around: [0; TEXTURE_SIDE * TEXTURE_SIDE * 2] }; TEXTURES],
            textured: [0; 256],
            heights: [0; SIZE * SIZE],
            colors: [0; SIZE * SIZE],
            scale: 0.0,
            block: 0,
            ramps: 0,
            picture: [0; WIDTH * HEIGHT],
            depths: [0; WIDTH * HEIGHT],
            model: [0; SIZE * SIZE],
            told: 0,
            camera: Camera { x: 0.0, y: 0.0, moved: (0.0, 0.0), z: 0.0, sin: 0.0, cos: 0.0, horizon: 0.0, distance: 0.0 },
            found: (0.0, 0.0, 0.0),
        })
    };
}

fn with<R>(f: impl FnOnce(&mut Engine) -> R) -> R {
    ENGINE.with_borrow_mut(f)
}

fn cell(x: i32, y: i32) -> usize {
    (y as usize & (SIZE - 1)) * SIZE + (x as usize & (SIZE - 1))
}

/// `floor` for the values met here, without a library call.
fn floor(value: f32) -> i32 {
    let cut = value as i32;
    cut - i32::from(value < cut as f32)
}

/// The pixel that stands for its neighbors when `mask` is -2, -4, -8... With -1, itself.
fn coarse(pixel: i32, mask: i32) -> i32 {
    pixel & mask | -mask >> 1
}

fn packed(depth: f32) -> u16 {
    (depth * DEPTH_UNIT) as u16
}

/// 16 levels of mist, that start at 70 % of the view.
fn haze(depth: f32, distance: f32) -> i32 {
    ((depth / distance - 0.7) * (16.0 / 0.3)) as i32
}

fn sin_cos(degrees: f32) -> (f32, f32) {
    let radians = f64::from(degrees) * core::f64::consts::PI / 180.0;
    (libm::sin(radians) as f32, libm::cos(radians) as f32)
}

/// Eight shades of a color, from dark to light.
fn set_shades(first: i32, rgb: u32) {
    for shade in 0..SHADES {
        let light = 55 + shade as u32 * 9;
        let channel = |shift: u32| (((rgb >> shift) & 255) * light / 100).min(255) << shift;
        set_color(first + shade as i32, (channel(16) | channel(8) | channel(0)) as i32);
    }
}

/// A message written without allocating: the memory of a library does not grow.
struct Line {
    bytes: [u8; 160],
    length: usize,
}

impl Write for Line {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.length + text.len();
        self.bytes.get_mut(self.length..end).ok_or(fmt::Error)?.copy_from_slice(text.as_bytes());
        self.length = end;
        Ok(())
    }
}

/// Where a model is, and how it stands.
struct Pose {
    at: [f32; 3],
    /// Side of a cube.
    size: f32,
    angle: f32,
    pitch: f32,
    roll: f32,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Engine {
    fn near_height(&self, x: f32, y: f32) -> f32 {
        let (cx, cy) = (floor(x), floor(y));
        let (tx, ty) = (x - cx as f32, y - cy as f32);
        let at = |dx, dy| f32::from(self.heights[cell(cx + dx, cy + dy)]);
        mix(mix(at(0, 0), at(1, 0), tx), mix(at(0, 1), at(1, 1), tx), ty) * self.scale
    }

    /// Height of the ground, as it is drawn.
    fn ground(&self, x: f32, y: f32) -> f32 {
        if self.block == 0 { self.near_height(x, y) } else { self.cube(floor(x) & !(self.block - 1), floor(y) & !(self.block - 1)).0 }
    }

    /// Top of the pile of cubes that starts at this cell, and its color.
    fn cube(&self, x: i32, y: i32) -> (f32, u8) {
        let index = cell(x + self.block / 2, y + self.block / 2);
        // A power of two: multiplying by its inverse gives the same number as a division, for a third of the work.
        let (size, inverse) = (self.block as f32, 1.0 / self.block as f32);
        let height = floor(f32::from(self.heights[index]) * self.scale * inverse + 0.5) as f32 * size;
        let color = i32::from(self.colors[index]);
        // The invented landscape has shades for its slopes: cubes have their own light.
        let top = if self.ramps > 0 { self.ramps + ((color - self.ramps) | (SHADES as i32 - 1)) } else { color };
        (height, top as u8)
    }

    /// Reads the textures again for each picture: they are small, and the game may load others at any time. Tells whether there are any.
    fn read_textures(&mut self) -> bool {
        self.textured.fill(0);
        for (index, slot) in self.textures.iter_mut().enumerate() {
            let Some((color, top, side)) = texture(index as i32) else { return index > 0 };
            // The console checked them, but the game may have replaced an image since then.
            let sizes = (read_image(top, &mut slot.top), read_image(side, &mut slot.around));
            if let (Some((width @ (4 | 8 | 16), height)), Some((around, rows))) = sizes
                && height == width
                && around == width
                && (rows == width || rows == 2 * width)
            {
                (slot.side, slot.levels) = (width, rows / width);
                self.textured[color as usize..][..SHADES].fill(index as u8 + 1);
            }
        }
        true
    }

    /// Follows each column of the screen from cube to cube, front to back. Without textures, it does nothing about them.
    fn draw_cubes<const TEXTURED: bool>(&mut self) {
        let Camera { x, y, z, sin, cos, horizon, distance, .. } = self.camera;
        self.clear();
        let size = self.block as f32;
        // Exact, because the size is a power of two.
        let inverse = 1.0 / size;
        for column in 0..WIDTH {
            let side = (column as f32 + 0.5 - (WIDTH / 2) as f32) / FOCAL;
            let (dx, dy) = (sin + cos * side, sin * side - cos);
            let (mut bx, mut by) = (floor(x / size) * self.block, floor(y / size) * self.block);
            // Depth of the next edge in each direction, and between two edges.
            let first = |position: f32, start: i32, d: f32| {
                if d > 0.0 { (start as f32 + size - position) / d } else if d < 0.0 { (start as f32 - position) / d } else { f32::MAX }
            };
            let (mut next_x, mut next_y) = (first(x, bx, dx), first(y, by, dy));
            let (step_x, step_y) = ((size / dx).abs(), (size / dy).abs());
            let mut covered = HEIGHT as i32;
            let (mut near, mut from_x) = (0.05f32, false);
            while near < distance && covered > 0 {
                let far = next_x.min(next_y).max(near);
                let (height, top) = self.cube(bx, by);
                let line = |depth: f32| ((horizon + (z - height) * FOCAL / depth) as i32).clamp(0, HEIGHT as i32);
                let (front, back) = (line(near), line(far));
                // Most piles are behind others: nothing else is computed for them.
                if front.min(back) < covered {
                    let haze = haze(near, distance);
                    let outlined = size * FOCAL / near > OUTLINED;
                    let texture = if TEXTURED { self.textured[usize::from(top)] } else { 0 };
                    let texture = usize::from(texture).checked_sub(1);
                    // Far away, one pixel out of 2, 4, 8... so that each one stays larger than a pixel of the screen.
                    let mask = texture.map_or(0, |t| {
                        let (side, wide) = (self.textures[t].side, size * FOCAL / near);
                        let mut skip = 1;
                        while (skip as f32) * wide < side as f32 && skip < side {
                            skip *= 2;
                        }
                        -skip
                    });
                    let edge = |v: f32| {
                        let cubes = v * inverse;
                        !(0.07..=0.93).contains(&(cubes - floor(cubes) as f32))
                    };

                    // The face turned to the camera, then the top.
                    let limit = front;
                    if limit < covered {
                        let along = if from_x { y + dy * near } else { x + dx * near };
                        let color = top.saturating_sub(if from_x { 3 } else { 5 });
                        if let Some(texture) = texture {
                            let dark = if from_x { 3 } else { 5 };
                            self.plot_side(column, limit..covered, texture, mask, along / size, (height - z) / size, near, dark, haze);
                            covered = limit;
                        }
                        let upright = outlined && edge(along);
                        for row in limit..covered {
                            let level = z - (row as f32 + 0.5 - horizon) * near / FOCAL;
                            self.plot(column, row, near, color, upright || outlined && edge(level), haze);
                        }
                        covered = limit;
                    }
                    let limit = back;
                    if limit < covered {
                        if let Some(texture) = texture {
                            let side = self.textures[texture].side;
                            let scale = side as f32 / size;
                            for row in limit..covered {
                                let depth = (z - height) * FOCAL / (row as f32 + 0.5 - horizon);
                                let (u, v) = (floor((x + dx * depth) * scale), floor((y + dy * depth) * scale));
                                let pixel = coarse(v & (side - 1), mask) * side + coarse(u & (side - 1), mask);
                                self.plot(column, row, depth, self.textures[texture].top[pixel as usize], false, haze);
                            }
                            covered = limit;
                        }
                        for row in limit..covered {
                            let depth = (z - height) * FOCAL / (row as f32 + 0.5 - horizon);
                            self.plot(column, row, depth, top, outlined && (edge(x + dx * depth) || edge(y + dy * depth)), haze);
                        }
                        covered = limit;
                    }
                }

                from_x = next_x < next_y;
                if from_x {
                    bx += if dx > 0.0 { self.block } else { -self.block };
                    next_x += step_x;
                } else {
                    by += if dy > 0.0 { self.block } else { -self.block };
                    next_y += step_y;
                }
                near = far;
            }
        }
        draw_pixels(0, 0, WIDTH as i32, HEIGHT as i32, &self.picture);
    }

    /// A column of the side of a pile. `along` and `below` are counted in cubes, `below` is the top of the pile under the eye.
    #[allow(clippy::too_many_arguments)]
    fn plot_side(
        &mut self, column: usize, rows: core::ops::Range<i32>, texture: usize, mask: i32, along: f32, below: f32, near: f32, dark: u8, haze: i32,
    ) {
        let Texture { side, levels, .. } = self.textures[texture];
        let u = coarse(floor(along * side as f32) & (side - 1), mask);
        let step = near / (FOCAL * self.block as f32);
        for row in rows {
            let down = below + (row as f32 + 0.5 - self.camera.horizon) * step;
            let v = floor(down * side as f32).max(0);
            // Under the first cube, the last drawing repeats.
            let v = (v / side).min(levels - 1) * side + coarse(v & (side - 1), mask);
            let color = self.textures[texture].around[(v * side + u) as usize];
            self.plot(column, row, near, color.saturating_sub(dark), false, haze);
        }
    }

    fn plot(&mut self, column: usize, row: i32, depth: f32, color: u8, edge: bool, haze: i32) {
        if i32::from(BAYER[row as usize & 3][column & 3]) >= haze {
            let index = row as usize * WIDTH + column;
            self.picture[index] = color.saturating_sub(u8::from(edge) * 2);
            self.depths[index] = packed(depth);
        }
    }

    fn clear(&mut self) {
        self.picture.fill(0);
        self.depths.fill(NOTHING);
    }

    /// Draws the cubes of `self.model` that nothing hides: one ray per pixel, from cube to cube.
    /// `sizes` counts the cubes to the right, to the front and up.
    fn draw_model(&mut self, sizes: [usize; 3], pose: &Pose, flash: u8) {
        let numbers = [pose.at[0], pose.at[1], pose.at[2], pose.size, pose.angle, pose.pitch, pose.roll];
        if !numbers.iter().all(|n| n.abs() < 1e6) {
            return;
        }
        let Camera { z: eye, sin, cos, horizon, distance, .. } = self.camera;
        // Everything is seen from the eye: to the right, ahead, up.
        let (dx, dy) = self.away(pose.at[0], pose.at[1]);
        let center = [dx * cos + dy * sin, dx * sin - dy * cos, pose.at[2] - eye];
        let (sy, cy) = sin_cos(pose.angle);
        let ((sp, cp), (sr, cr)) = (sin_cos(pose.pitch), sin_cos(pose.roll));
        // The three directions of the model, on the map (x, y) and up.
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0f32]].map(|[right, front, up]: [f32; 3]| {
            let (right, up) = (right * cr + up * sr, up * cr - right * sr);
            let (front, up) = (front * cp - up * sp, front * sp + up * cp);
            [right * cy + front * sy, right * sy - front * cy, up]
        });
        let seen = axes.map(|[x, y, up]| [x * cos + y * sin, x * sin - y * cos, up]);
        let half = sizes.map(|n| n as f32 / 2.0);

        // The part of the screen to look at.
        let corners: [[f32; 3]; 8] = core::array::from_fn(|corner| {
            let along = |axis: usize| if corner >> axis & 1 == 0 { -half[axis] } else { half[axis] } * pose.size;
            core::array::from_fn(|side| center[side] + (0..3).map(|axis| seen[axis][side] * along(axis)).sum::<f32>())
        });
        let (nearest, farthest) = corners.iter().fold((f32::MAX, f32::MIN), |(low, high), at| (low.min(at[1]), high.max(at[1])));
        if farthest < NEAREST || nearest > distance || !(pose.size > 0.0) {
            return;
        }
        let (mut left, mut right, mut top, mut bottom) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        let mut include = |[aside, ahead, up]: [f32; 3]| {
            let zoom = FOCAL / ahead;
            let (column, row) = ((WIDTH / 2) as f32 + aside * zoom, horizon - up * zoom);
            (left, right) = (left.min(column), right.max(column));
            (top, bottom) = (top.min(row), bottom.max(row));
        };
        for (corner, &at) in corners.iter().enumerate() {
            if at[1] >= NEAREST {
                include(at);
                continue;
            }
            // Too close or behind the eye: the part that shows begins where the three edges of this corner come to `NEAREST`.
            for axis in 0..3 {
                let other = corners[corner ^ 1 << axis];
                if other[1] >= NEAREST {
                    let part = (NEAREST - at[1]) / (other[1] - at[1]);
                    include([mix(at[0], other[0], part), NEAREST, mix(at[2], other[2], part)]);
                }
            }
        }
        let (left, right) = (left.max(0.0) as usize, (right + 1.0).clamp(0.0, WIDTH as f32) as usize);
        let (top, bottom) = (top.max(0.0) as usize, (bottom + 1.0).clamp(0.0, HEIGHT as f32) as usize);
        if left >= right || top >= bottom {
            return;
        }

        // The eye among the cubes, and what one cell ahead means for each axis.
        let start: [f32; 3] = core::array::from_fn(|a| half[a] - (0..3).map(|side| center[side] * seen[a][side]).sum::<f32>() / pose.size);
        // Same light as the cubes of the ground: strong from above, then along x, then along y.
        let levels: [[u8; 2]; 3] = core::array::from_fn(|a| {
            let [x, y, up] = axes[a];
            [-1.0, 1.0].map(|way: f32| (up * up * if up * way > 0.0 { 7.0 } else { 1.0 } + x * x * 4.0 + y * y * 2.0 + 0.5) as u8)
        });
        for row in top..bottom {
            let rise = (horizon - row as f32 - 0.5) / FOCAL;
            for column in left..right {
                let side = (column as f32 + 0.5 - (WIDTH / 2) as f32) / FOCAL;
                let index = row * WIDTH + column;
                let ray: [f32; 3] = core::array::from_fn(|a| (seen[a][0] * side + seen[a][1] + seen[a][2] * rise) / pose.size);
                let inverse = ray.map(|r| 1.0 / r);
                let (mut depth, mut leave, mut axis) = (NEAREST, f32::MAX, 3);
                for a in 0..3 {
                    let limits = [-start[a] * inverse[a], (sizes[a] as f32 - start[a]) * inverse[a]];
                    let enter = limits[0].min(limits[1]);
                    if enter > depth {
                        (depth, axis) = (enter, a);
                    }
                    leave = leave.min(limits[0].max(limits[1]));
                }
                if !(depth < leave) || packed(depth) >= self.depths[index] {
                    continue;
                }
                let mut cube: [i32; 3] = core::array::from_fn(|a| {
                    let last = sizes[a] as i32 - 1;
                    if a == axis { if ray[a] > 0.0 { 0 } else { last } } else { floor(start[a] + ray[a] * depth).clamp(0, last) }
                });
                let mut next: [f32; 3] = core::array::from_fn(|a| {
                    // A ray along a face never crosses it.
                    if ray[a] == 0.0 { f32::MAX } else { (cube[a] as f32 + f32::from(u8::from(ray[a] > 0.0)) - start[a]) * inverse[a] }
                });
                let found = loop {
                    // Layers from the top, rows from the front.
                    let (layer, line) = (sizes[2] - 1 - cube[2] as usize, sizes[1] - 1 - cube[1] as usize);
                    let found = self.model[(layer * sizes[1] + line) * sizes[0] + cube[0] as usize];
                    if found != 0 {
                        break found;
                    }
                    axis = if next[0] < next[1] && next[0] < next[2] { 0 } else if next[1] < next[2] { 1 } else { 2 };
                    depth = next[axis];
                    cube[axis] += if ray[axis] > 0.0 { 1 } else { -1 };
                    if !(0..sizes[axis] as i32).contains(&cube[axis]) {
                        break 0;
                    }
                    next[axis] += inverse[axis].abs();
                };
                if found == 0 || depth > distance || packed(depth) >= self.depths[index] {
                    continue;
                }
                if i32::from(BAYER[row & 3][column & 3]) < haze(depth, distance) {
                    continue;
                }
                let first = if flash == 0 { found } else { flash };
                let level = if axis < 3 { levels[axis][usize::from(ray[axis] < 0.0)] } else { 0 };
                let outlined = pose.size * FOCAL / depth > OUTLINED;
                let edge = outlined && (0..3).filter(|a| *a != axis).any(|a| !(0.07..=0.93).contains(&(start[a] + ray[a] * depth - cube[a] as f32)));
                self.picture[index] = first.saturating_add(level.saturating_sub(u8::from(edge) * 2));
                self.depths[index] = packed(depth);
            }
        }
        draw_pixels(0, top as i32, WIDTH as i32, (bottom - top) as i32, &self.picture[top * WIDTH..bottom * WIDTH]);
    }

    /// From the camera to a point of the map. The map repeats: a point too far to be seen
    /// stands for its nearest copy.
    fn away(&self, x: f32, y: f32) -> (f32, f32) {
        let camera = &self.camera;
        let near = |delta: f32| if delta.abs() <= MAX_DISTANCE { delta } else { delta - floor(delta / SIZE as f32 + 0.5) as f32 * SIZE as f32 };
        (near(x - camera.moved.0 - camera.x), near(y - camera.moved.1 - camera.y))
    }

    fn draw_smooth(&mut self) {
        let Camera { x, y, z, sin, cos, horizon, distance, .. } = self.camera;
        self.clear();
        // First line already covered, for each column. Everything is drawn front to back.
        let mut covered = [HEIGHT as i32; WIDTH];
        let mut depth = 1.0f32;
        while depth < distance {
            let zoom = FOCAL / depth;
            let step = depth / FOCAL;
            let mut u = x + sin * depth - cos * step * (WIDTH / 2) as f32;
            let mut v = y - cos * depth - sin * step * (WIDTH / 2) as f32;
            // Far away, more and more pixels let the sky through.
            let haze = haze(depth, distance);
            for (column, covered) in covered.iter_mut().enumerate() {
                let index = cell(floor(u), floor(v));
                let height = if depth < SMOOTH { self.near_height(u, v) } else { f32::from(self.heights[index]) * self.scale };
                let line = ((horizon + (z - height) * zoom) as i32).max(0);
                if line < *covered {
                    let color = self.colors[index];
                    for row in line..*covered {
                        let hidden = i32::from(BAYER[row as usize & 3][column & 3]) < haze;
                        if !hidden {
                            self.picture[row as usize * WIDTH + column] = color;
                            self.depths[row as usize * WIDTH + column] = packed(depth);
                        }
                    }
                    *covered = line;
                }
                u += cos * step;
                v += sin * step;
            }
            depth += (depth * 0.008).max(0.25);
        }
        draw_pixels(0, 0, WIDTH as i32, HEIGHT as i32, &self.picture);
    }

    fn project(&mut self, x: f32, y: f32, z: f32) -> bool {
        let (dx, dy) = self.away(x, y);
        let camera = &self.camera;
        let ahead = dx * camera.sin - dy * camera.cos;
        let right = dx * camera.cos + dy * camera.sin;
        if ahead < 1.0 || ahead > camera.distance {
            return false;
        }
        let zoom = FOCAL / ahead;
        self.found = ((WIDTH / 2) as f32 + right * zoom, camera.horizon + (camera.z - z) * zoom, zoom);
        // Walks from the eye to the point: the ground must stay below the line of sight.
        let steps = ahead as i32;
        (1..steps).all(|i| {
            let t = i as f32 / steps as f32;
            self.ground(camera.x + dx * t, camera.y + dy * t) <= mix(camera.z, z, t)
        })
    }

    /// Smooth random heights that repeat every `SIZE` cells.
    fn invent(&mut self, seed: u32) {
        let random = |x: u32, y: u32, octave: u32| {
            let mut h = seed ^ x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77) ^ octave.wrapping_mul(0xc2b2_ae3d);
            h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
            h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
            ((h ^ (h >> 15)) & 0xffff) as f32 / 65535.0
        };
        for y in 0..SIZE as u32 {
            for x in 0..SIZE as u32 {
                let (mut sum, mut weight) = (0.0, 0.5);
                for octave in 0..6 {
                    let (cells, length) = (4 << octave, SIZE as u32 >> (2 + octave));
                    let (cx, cy) = (x / length, y / length);
                    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
                    let (tx, ty) = (ease((x % length) as f32 / length as f32), ease((y % length) as f32 / length as f32));
                    let at = |dx, dy| random((cx + dx) % cells, (cy + dy) % cells, octave);
                    sum += weight * mix(mix(at(0, 0), at(1, 0), tx), mix(at(0, 1), at(1, 1), tx), ty);
                    weight *= 0.48;
                }
                // Flat lakes, soft hills, steep mountains.
                let land = ((sum - 0.36) / 0.47).clamp(0.0, 1.0);
                self.heights[cell(x as i32, y as i32)] = (30.0 + 225.0 * land * land.max(0.35)) as u8;
            }
        }
    }

    /// Picks a color from the height, and a shade from the slope towards the light.
    fn paint(&mut self, first_color: i32) {
        const MATERIALS: [(u8, u32); 7] =
            [(30, 0x2f6fc0), (36, 0xd9c48a), (80, 0x5fae45), (120, 0x3d8a3c), (160, 0x7a6a52), (195, 0x8c8a92), (255, 0xf2f5fb)];
        for (material, (_, rgb)) in MATERIALS.iter().enumerate() {
            set_shades(first_color + (material * SHADES) as i32, *rgb);
        }
        for y in 0..SIZE as i32 {
            for x in 0..SIZE as i32 {
                let height = |dx: i32, dy: i32| i32::from(self.heights[cell(x + dx, y + dy)]);
                let here = height(0, 0);
                let uneven = if here > 30 { (x * 7 + y * 13 + x * y) % 5 - 2 } else { 0 };
                let material = MATERIALS.iter().position(|(top, _)| here + uneven * 2 <= i32::from(*top)).unwrap_or(6);
                let slope = height(1, 1) - height(-1, -1);
                let shade = (5 + slope / 5).clamp(0, SHADES as i32 - 1);
                self.colors[cell(x, y)] = (first_color + material as i32 * SHADES as i32 + shade) as u8;
            }
        }
    }
}

#[unsafe(export_name = "landscape")]
pub extern "C" fn landscape(seed: i32, first_color: i32) {
    with(|e| {
        e.scale = 0.25;
        e.invent(seed as u32);
        e.ramps = first_color.clamp(1, 200);
        e.paint(e.ramps);
    });
}

#[unsafe(export_name = "load")]
pub extern "C" fn load(heights_image: i32, colors_image: i32, scale: f32) {
    with(|e| {
        let wanted = Some((SIZE as i32, SIZE as i32));
        if read_image(heights_image, &mut e.heights) != wanted || read_image(colors_image, &mut e.colors) != wanted {
            log("voxel.load: both images must be 256x256");
        }
        e.scale = scale;
        e.ramps = 0;
    });
}

#[unsafe(export_name = "blocks")]
pub extern "C" fn blocks(size: i32) {
    with(|e| {
        e.block = match size {
            2 | 4 | 8 | 16 => size,
            0 => 0,
            _ => {
                log("voxel.blocks: the size must be 0, 2, 4, 8 or 16");
                0
            }
        }
    });
}

#[unsafe(export_name = "height")]
pub extern "C" fn height(x: f32, y: f32) -> f32 {
    with(|e| e.ground(x, y))
}

impl Engine {
    /// A mistake is told once, not on every frame.
    fn warn(&mut self, bit: u8, message: fmt::Arguments) {
        if self.told & 1 << bit == 0 {
            self.told |= 1 << bit;
            let mut line = Line { bytes: [0; 160], length: 0 };
            let _ = line.write_fmt(message);
            log(core::str::from_utf8(&line.bytes[..line.length]).unwrap_or_default());
        }
    }

    fn place(&mut self, x: f32, y: f32, z: f32, angle: f32, horizon: f32, distance: f32) {
        let (sin, cos) = sin_cos(angle);
        // Kept near 0, where numbers are the most precise.
        let moved = [x, y].map(|v| floor(v / SIZE as f32) as f32 * SIZE as f32);
        self.camera = Camera {
            x: x - moved[0], y: y - moved[1], moved: (moved[0], moved[1]), z, sin, cos, horizon, distance: distance.clamp(2.0, MAX_DISTANCE),
        };
    }
}

#[unsafe(export_name = "draw")]
pub extern "C" fn draw(x: f32, y: f32, z: f32, angle: f32, horizon: f32, distance: f32) {
    with(|e| {
        e.place(x, y, z, angle, horizon, distance);
        if e.block == 0 {
            e.draw_smooth();
        } else if e.read_textures() {
            e.draw_cubes::<true>();
        } else {
            e.draw_cubes::<false>();
        }
    });
}

#[unsafe(export_name = "look")]
pub extern "C" fn look(x: f32, y: f32, z: f32, angle: f32, horizon: f32, distance: f32) {
    with(|e| {
        e.place(x, y, z, angle, horizon, distance);
        e.clear();
        draw_pixels(0, 0, WIDTH as i32, HEIGHT as i32, &e.picture);
    });
}

/// `model` and `materials` are numbers given by the console, -1 for the materials of the model.
#[unsafe(export_name = "drawModel")]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn draw_model(model: i32, materials: i32, x: f32, y: f32, z: f32, size: f32, angle: f32, pitch: f32, roll: f32, flash: i32) {
    with(|e| {
        let Some(sizes) = copy_model(model, materials, &mut e.model) else {
            e.warn(0, format_args!("warning: voxel.drawModel: model {model} cannot be read with materials {materials}"));
            return;
        };
        e.draw_model(sizes, &Pose { at: [x, y, z], size, angle, pitch, roll }, flash.clamp(0, 255) as u8);
    });
}

#[unsafe(export_name = "drawModelImage")]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn draw_model_image(image: i32, layers: i32, x: f32, y: f32, z: f32, size: f32, angle: f32, pitch: f32, roll: f32, flash: i32) {
    with(|e| {
        let Some((width, height)) = read_image(image, &mut e.model) else {
            e.warn(1, format_args!("warning: voxel.drawModelImage: image {image} was never loaded"));
            return;
        };
        if layers < 1 || height % layers != 0 {
            e.warn(2, format_args!("warning: voxel.drawModelImage: image {image} is {height} rows high, which does not make {layers} layers"));
            return;
        }
        let sizes = [width as usize, (height / layers) as usize, layers as usize];
        e.draw_model(sizes, &Pose { at: [x, y, z], size, angle, pitch, roll }, flash.clamp(0, 255) as u8);
    });
}

#[unsafe(export_name = "drawCube")]
pub extern "C" fn draw_cube(x: f32, y: f32, z: f32, size: f32, color: i32) {
    with(|e| {
        e.model[0] = color.clamp(0, 255) as u8;
        e.draw_model([1, 1, 1], &Pose { at: [x, y, z], size, angle: 0.0, pitch: 0.0, roll: 0.0 }, 0);
    });
}

#[unsafe(export_name = "project")]
pub extern "C" fn project(x: f32, y: f32, z: f32) -> i32 {
    with(|e| i32::from(e.project(x, y, z)))
}

#[unsafe(export_name = "screenX")]
pub extern "C" fn screen_x() -> f32 {
    with(|e| e.found.0)
}

#[unsafe(export_name = "screenY")]
pub extern "C" fn screen_y() -> f32 {
    with(|e| e.found.1)
}

#[unsafe(export_name = "scale")]
pub extern "C" fn scale() -> f32 {
    with(|e| e.found.2)
}
