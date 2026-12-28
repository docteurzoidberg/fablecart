//! Voxel landscape library: one WebAssembly module, used by every language.
//!
//! Its functions only take and return numbers, because its memory is not the one of the
//! game. Larger data goes through the images of the console.

use cart_sdk::{draw_pixels, log, read_image, set_color};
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
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

struct Camera {
    x: f32,
    y: f32,
    z: f32,
    sin: f32,
    cos: f32,
    horizon: f32,
    distance: f32,
}

struct Engine {
    heights: [u8; SIZE * SIZE],
    colors: [u8; SIZE * SIZE],
    scale: f32,
    /// Size of the cubes, in cells. 0 draws a smooth ground.
    block: i32,
    /// First palette entry of the invented landscape, or 0 with a map of the game.
    ramps: i32,
    picture: [u8; WIDTH * HEIGHT],
    camera: Camera,
    found: (f32, f32, f32),
}

thread_local! {
    // Only zeros, so that these tables take no room in the file.
    static ENGINE: RefCell<Engine> = const {
        RefCell::new(Engine {
            heights: [0; SIZE * SIZE],
            colors: [0; SIZE * SIZE],
            scale: 0.0,
            block: 0,
            ramps: 0,
            picture: [0; WIDTH * HEIGHT],
            camera: Camera { x: 0.0, y: 0.0, z: 0.0, sin: 0.0, cos: 0.0, horizon: 0.0, distance: 0.0 },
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
        let size = self.block as f32;
        let height = floor(f32::from(self.heights[index]) * self.scale / size + 0.5) as f32 * size;
        let color = i32::from(self.colors[index]);
        // The invented landscape has shades for its slopes: cubes have their own light.
        let top = if self.ramps > 0 { self.ramps + ((color - self.ramps) | (SHADES as i32 - 1)) } else { color };
        (height, top as u8)
    }

    /// Follows each column of the screen from cube to cube, front to back.
    fn draw_cubes(&mut self) {
        let Camera { x, y, z, sin, cos, horizon, distance } = self.camera;
        self.picture.fill(0);
        let size = self.block as f32;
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
                let haze = ((near / distance - 0.7) * (16.0 / 0.3)) as i32;
                let outlined = size * FOCAL / near > OUTLINED;
                let line = |depth: f32| ((horizon + (z - height) * FOCAL / depth) as i32).clamp(0, HEIGHT as i32);
                let edge = |v: f32| {
                    let part = v / size - floor(v / size) as f32;
                    !(0.07..=0.93).contains(&part)
                };

                // The face turned to the camera, then the top.
                let limit = line(near);
                if limit < covered {
                    let along = if from_x { y + dy * near } else { x + dx * near };
                    let color = top.saturating_sub(if from_x { 3 } else { 5 });
                    let upright = outlined && edge(along);
                    for row in limit..covered {
                        let level = z - (row as f32 + 0.5 - horizon) * near / FOCAL;
                        self.plot(column, row, color, upright || outlined && edge(level), haze);
                    }
                    covered = limit;
                }
                let limit = line(far);
                if limit < covered {
                    for row in limit..covered {
                        let depth = (z - height) * FOCAL / (row as f32 + 0.5 - horizon);
                        self.plot(column, row, top, outlined && (edge(x + dx * depth) || edge(y + dy * depth)), haze);
                    }
                    covered = limit;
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

    fn plot(&mut self, column: usize, row: i32, color: u8, edge: bool, haze: i32) {
        if i32::from(BAYER[row as usize & 3][column & 3]) >= haze {
            self.picture[row as usize * WIDTH + column] = color.saturating_sub(u8::from(edge) * 2);
        }
    }

    fn draw_smooth(&mut self) {
        let Camera { x, y, z, sin, cos, horizon, distance } = self.camera;
        self.picture.fill(0);
        // First line already covered, for each column. Everything is drawn front to back.
        let mut covered = [HEIGHT as i32; WIDTH];
        let mut depth = 1.0f32;
        while depth < distance {
            let zoom = FOCAL / depth;
            let step = depth / FOCAL;
            let mut u = x + sin * depth - cos * step * (WIDTH / 2) as f32;
            let mut v = y - cos * depth - sin * step * (WIDTH / 2) as f32;
            // Far away, more and more pixels let the sky through.
            let haze = ((depth / distance - 0.7) * (16.0 / 0.3)) as i32;
            for (column, covered) in covered.iter_mut().enumerate() {
                let index = cell(floor(u), floor(v));
                let height = if depth < SMOOTH { self.near_height(u, v) } else { f32::from(self.heights[index]) * self.scale };
                let line = ((horizon + (z - height) * zoom) as i32).max(0);
                if line < *covered {
                    let color = self.colors[index];
                    for row in line..*covered {
                        let hidden = i32::from(BAYER[row as usize & 3][column & 3]) < haze;
                        self.picture[row as usize * WIDTH + column] = if hidden { 0 } else { color };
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
        let camera = &self.camera;
        // The map repeats: look at the nearest copy of the point.
        let near = |delta: f32| delta - floor(delta / SIZE as f32 + 0.5) as f32 * SIZE as f32;
        let (dx, dy) = (near(x - camera.x), near(y - camera.y));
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
            for shade in 0..SHADES {
                let light = 55 + shade as u32 * 9;
                let channel = |shift: u32| (((rgb >> shift) & 255) * light / 100).min(255) << shift;
                set_color(first_color + (material * SHADES + shade) as i32, (channel(16) | channel(8) | channel(0)) as i32);
            }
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

#[unsafe(export_name = "draw")]
pub extern "C" fn draw(x: f32, y: f32, z: f32, angle: f32, horizon: f32, distance: f32) {
    let radians = f64::from(angle) * core::f64::consts::PI / 180.0;
    with(|e| {
        let (sin, cos) = (libm::sin(radians) as f32, libm::cos(radians) as f32);
        // Kept near 0, where numbers are the most precise.
        let wrap = |v: f32| v - floor(v / SIZE as f32) as f32 * SIZE as f32;
        e.camera = Camera { x: wrap(x), y: wrap(y), z, sin, cos, horizon, distance: distance.clamp(2.0, MAX_DISTANCE) };
        if e.block == 0 { e.draw_smooth() } else { e.draw_cubes() }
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
