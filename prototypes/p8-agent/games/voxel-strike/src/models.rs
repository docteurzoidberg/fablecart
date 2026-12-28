//! Voxel models: their drawings, and the painter that turns them into images cube by cube.
//!
//! The world uses three axes: x to the right, d (distance) forward, z up. A model has the same
//! ones: its front looks towards its own +d.

use crate::palette::{FLASH, MATERIALS, MODELS, SHADES};
use cart_sdk::{SpriteOptions, load_pixels, sprite_with};

/// Distance from the eye to the screen, in pixels, in the pictures of the voxel library.
pub const FOCAL: f32 = 160.0;

pub type Vec3 = [f32; 3];
/// The directions of the three axes of a model in the world.
pub type Basis = [Vec3; 3];

/// Angles in degrees. Yaw turns to the right, pitch raises the front, roll lowers the right side.
pub fn basis(yaw: f32, pitch: f32, roll: f32) -> Basis {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    let (sr, cr) = roll.to_radians().sin_cos();
    let turn = |[x, d, z]: Vec3| {
        let (x, z) = (x * cr + z * sr, z * cr - x * sr);
        let (d, z) = (d * cp - z * sp, d * sp + z * cp);
        [x * cy + d * sy, d * cy - x * sy, z]
    };
    [turn([1.0, 0.0, 0.0]), turn([0.0, 1.0, 0.0]), turn([0.0, 0.0, 1.0])]
}

/// Where the camera is. It always looks straight ahead.
#[derive(Clone, Copy, Default)]
pub struct View {
    pub x: f32,
    pub d: f32,
    pub z: f32,
    pub horizon: f32,
}

/// A point on the screen, with the size of one unit of the world there.
#[derive(Clone, Copy)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub depth: f32,
}

impl View {
    pub fn place(&self, x: f32, d: f32, z: f32) -> Option<Spot> {
        let depth = d - self.d;
        if depth < 5.0 {
            return None;
        }
        let scale = FOCAL / depth;
        Some(Spot { x: 160.0 + (x - self.x) * scale, y: self.horizon - (z - self.z) * scale, scale, depth })
    }
}

#[derive(Clone)]
pub struct Model {
    /// Number of cubes along x, d and z.
    pub size: [usize; 3],
    /// 0 is empty, otherwise the material plus one.
    cells: Vec<u8>,
    /// Size of a cube in the world.
    pub unit: f32,
}

impl Model {
    fn index(&self, [x, d, z]: [usize; 3]) -> usize {
        (z * self.size[1] + d) * self.size[0] + x
    }

    /// Material of a cube, given its place from the center of the model.
    pub fn build(size: [usize; 3], unit: f32, paint: impl Fn(f32, f32, f32) -> Option<char>) -> Self {
        let mut model = Self { size, cells: vec![0; size.iter().product()], unit };
        for z in 0..size[2] {
            for d in 0..size[1] {
                for x in 0..size[0] {
                    let middle = |value: usize, axis: usize| value as f32 - (size[axis] as f32 - 1.0) / 2.0;
                    if let Some(letter) = paint(middle(x, 0), middle(d, 1), middle(z, 2)) {
                        let index = model.index([x, d, z]);
                        model.cells[index] = material(letter) + 1;
                    }
                }
            }
        }
        model
    }

    /// Layers from top to bottom, each one a list of rows from front to back. A row goes from the
    /// middle to the side, and the other side is its mirror. Short rows end with empty cubes.
    fn mirrored(unit: f32, layers: &[&[&str]]) -> Self {
        let half = layers.iter().flat_map(|layer| layer.iter()).map(|row| row.len()).max().unwrap_or(1);
        let depth = layers.iter().map(|layer| layer.len()).max().unwrap_or(1);
        let size = [half * 2 - 1, depth, layers.len()];
        Self::build(size, unit, |x, d, z| {
            let layer = layers[((layers.len() as f32 - 1.0) / 2.0 - z) as usize];
            let row = layer.get(((depth as f32 - 1.0) / 2.0 - d) as usize)?;
            row.as_bytes().get(x.abs() as usize).map(|&byte| byte as char).filter(|&letter| letter != '.')
        })
    }

    /// A drawing seen from the back, made `depth` cubes thick.
    pub fn plate(unit: f32, depth: usize, rows: &[String]) -> Self {
        let size = [rows[0].len(), depth, rows.len()];
        Self::build(size, unit, |x, _, z| {
            let row = &rows[((size[2] as f32 - 1.0) / 2.0 - z) as usize];
            Some(row.as_bytes()[(x + (size[0] as f32 - 1.0) / 2.0) as usize] as char).filter(|&letter| letter != '.')
        })
    }

    /// Every cube left: material, and place in the world from the center of the model.
    pub fn cubes(&self, basis: &Basis) -> Vec<(u8, Vec3)> {
        let mut found = Vec::new();
        for z in 0..self.size[2] {
            for d in 0..self.size[1] {
                for x in 0..self.size[0] {
                    let cell = self.cells[self.index([x, d, z])];
                    if cell != 0 {
                        found.push((cell - 1, self.offset([x, d, z], basis)));
                    }
                }
            }
        }
        found
    }

    fn offset(&self, cell: [usize; 3], basis: &Basis) -> Vec3 {
        let mut place = [0.0; 3];
        for axis in 0..3 {
            let along = (cell[axis] as f32 - (self.size[axis] as f32 - 1.0) / 2.0) * self.unit;
            for (value, direction) in place.iter_mut().zip(basis[axis]) {
                *value += along * direction;
            }
        }
        place
    }

    /// Takes away the `count` cubes closest to a point of the world, given from the center.
    pub fn chip(&mut self, count: usize, near: Vec3, basis: &Basis) -> Vec<(u8, Vec3)> {
        let mut found: Vec<(f32, usize, Vec3)> = Vec::new();
        for z in 0..self.size[2] {
            for d in 0..self.size[1] {
                for x in 0..self.size[0] {
                    let index = self.index([x, d, z]);
                    if self.cells[index] != 0 {
                        let place = self.offset([x, d, z], basis);
                        let gap: f32 = place.iter().zip(near).map(|(a, b)| (a - b) * (a - b)).sum();
                        found.push((gap, index, place));
                    }
                }
            }
        }
        let count = count.min(found.len());
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found[..count].iter().map(|&(_, index, place)| (std::mem::take(&mut self.cells[index]) - 1, place)).collect()
    }
}

fn material(letter: char) -> u8 {
    MATERIALS.iter().position(|&(name, _)| name as char == letter).expect("a letter of MATERIALS") as u8
}

/// Paints models in images, one image per object and per frame.
pub struct Painter {
    pixels: Vec<u8>,
}

/// Direction of the light: from the left, above and behind the camera.
const LIGHT: Vec3 = [-0.42, -0.5, 0.757];
const LARGEST: f32 = 250.0;

impl Painter {
    pub fn new() -> Self {
        Self { pixels: Vec::new() }
    }

    /// Paints a model in an image. `slant` tells how the line of sight leaves the forward axis.
    /// Returns the size of the image, and the zoom to give to the sprite.
    pub fn paint(&mut self, image: i32, model: &Model, basis: &Basis, mut scale: f32, slant: [f32; 2], flash: bool) -> (i32, i32, f32) {
        // Each axis of the model becomes a step on the screen.
        let steps = |scale: f32| {
            basis.map(|[x, d, z]| [(x - slant[0] * d) * scale * model.unit, -(z - slant[1] * d) * scale * model.unit])
        };
        let mut axes = steps(scale);
        let extent = |axes: &[[f32; 2]; 3], side: usize| (0..3).map(|axis| axes[axis][side].abs() * model.size[axis] as f32).sum::<f32>() + 2.0;
        let largest = extent(&axes, 0).max(extent(&axes, 1));
        let mut zoom = 1.0;
        if largest > LARGEST {
            zoom = largest / LARGEST;
            scale /= zoom;
            axes = steps(scale);
        }
        let width = extent(&axes, 0).ceil() as usize;
        let height = extent(&axes, 1).ceil() as usize;
        self.pixels.clear();
        self.pixels.resize(width * height, 0);

        // Of each pair of opposite faces, only the one turned towards the eye is seen.
        let away = basis.map(|[x, d, z]| x * slant[0] + d + z * slant[1] > 0.0);
        let shades = std::array::from_fn::<u8, 3, _>(|axis| {
            let towards = if away[axis] { -1.0 } else { 1.0 };
            let light: f32 = basis[axis].iter().zip(LIGHT).map(|(a, b)| a * b * towards).sum();
            1 + ((light * 0.62 + 0.42).clamp(0.0, 0.99) * 5.0) as u8
        });
        let order = |axis: usize, step: usize| if away[axis] { model.size[axis] - 1 - step } else { step };
        for step_z in 0..model.size[2] {
            for step_d in 0..model.size[1] {
                for step_x in 0..model.size[0] {
                    let cell = [order(0, step_x), order(1, step_d), order(2, step_z)];
                    let found = model.cells[model.index(cell)];
                    if found == 0 {
                        continue;
                    }
                    let color = MODELS as u8 + if flash { FLASH } else { found - 1 } * SHADES as u8;
                    for axis in 0..3 {
                        // A face against another cube is hidden.
                        let mut next = cell;
                        next[axis] = if away[axis] { cell[axis].wrapping_sub(1) } else { cell[axis] + 1 };
                        if next[axis] < model.size[axis] && model.cells[model.index(next)] != 0 {
                            continue;
                        }
                        let mut corner = [width as f32 / 2.0, height as f32 / 2.0];
                        for other in 0..3 {
                            let far_side = other == axis && !away[axis];
                            let along = cell[other] as f32 - model.size[other] as f32 / 2.0 + if far_side { 1.0 } else { 0.0 };
                            corner[0] += axes[other][0] * along;
                            corner[1] += axes[other][1] * along;
                        }
                        let shade = shades[axis];
                        self.face(width, height, corner, axes[(axis + 1) % 3], axes[(axis + 2) % 3], color + shade, color + shade.saturating_sub(2));
                    }
                }
            }
        }
        load_pixels(image, width as i32, height as i32, &self.pixels);
        (width as i32, height as i32, zoom)
    }

    /// Paints a model in the middle of a square image of a fixed size.
    pub fn paint_square(&mut self, image: i32, model: &Model, basis: &Basis, scale: f32, side: i32) {
        let (width, height, _) = self.paint(image, model, basis, scale, [0.0, 0.0], false);
        assert!(width <= side && height <= side, "image {image}: {width}x{height} does not fit in {side}");
        let mut square = vec![0; (side * side) as usize];
        let (left, top) = ((side - width) / 2, (side - height) / 2);
        for y in 0..height {
            for x in 0..width {
                square[((y + top) * side + x + left) as usize] = self.pixels[(y * width + x) as usize];
            }
        }
        load_pixels(image, side, side, &square);
    }

    /// Fills a parallelogram. Large ones get darker edges on two sides, like the cubes of the ground.
    fn face(&mut self, width: usize, height: usize, corner: [f32; 2], u: [f32; 2], v: [f32; 2], color: u8, edge: u8) {
        let area = u[0] * v[1] - u[1] * v[0];
        if area.abs() < 0.05 {
            return;
        }
        let range = |side: usize, limit: usize| {
            let low = corner[side] + u[side].min(0.0) + v[side].min(0.0);
            let high = corner[side] + u[side].max(0.0) + v[side].max(0.0);
            (low.floor().max(0.0) as usize, (high.ceil().max(0.0) as usize).min(limit))
        };
        let (left, right) = range(0, width);
        let (top, bottom) = range(1, height);
        let long = |side: [f32; 2]| (side[0] * side[0] + side[1] * side[1]).sqrt();
        let border = |side: [f32; 2]| if long(side) >= 4.5 { 1.0 / long(side) } else { -1.0 };
        let (border_u, border_v) = (border(u), border(v));
        const SLACK: f32 = 0.03;
        for y in top..bottom {
            for x in left..right {
                let (px, py) = (x as f32 + 0.5 - corner[0], y as f32 + 0.5 - corner[1]);
                let a = (px * v[1] - py * v[0]) / area;
                let b = (u[0] * py - u[1] * px) / area;
                if a >= -SLACK && a < 1.0 + SLACK && b >= -SLACK && b < 1.0 + SLACK {
                    self.pixels[y * width + x] = if a < border_u || b < border_v { edge } else { color };
                }
            }
        }
    }

    /// Paints a model where it stands in the world, and shows it.
    pub fn show(&mut self, image: i32, model: &Model, basis: &Basis, view: &View, [x, d, z]: Vec3, flash: bool) {
        let Some(spot) = view.place(x, d, z) else { return };
        if spot.x < -120.0 || spot.x > 440.0 || spot.y < -120.0 || spot.y > 360.0 {
            return;
        }
        let slant = [(x - view.x) / spot.depth, (z - view.z) / spot.depth];
        let (width, height, zoom) = self.paint(image, model, basis, spot.scale, slant, flash);
        let options = SpriteOptions { zoom, ..Default::default() };
        sprite_with(image, spot.x as i32 - width / 2, spot.y as i32 - height / 2, options);
    }
}

pub fn player() -> Model {
    Model::mirrored(0.85, &[
        &["", "", "", "", "", "", "", "...w", "...r", "...r"],
        &["", "", "", "c", "c", "w", "", "...w", "...w", "...r"],
        &["", "", "c", "cw", "cw", "ww", "ww", "wg.w", "wg.w", "dd.w"],
        &["w", "w", "ww", "wwg", "wwgw", "wwgwww", "wwggwwb", "gwggwwbb", "gwggwbb.", "docod..r"],
        &["", "", "g", "gg", "gg", "gg.d", "dg.d", "dg.d", "ddod", ".o"],
    ])
}

pub fn drone() -> Model {
    Model::mirrored(2.4, &[
        &["", "", "r...r", "r...r", "....r"],
        &["", "rr", "rrr.r", "rrr.r", "r...r"],
        &["yy", "rrr", "rrrrr", "rrrrr", "rr..d"],
        &["wy", "rrr", "rrrrr", "rrrrr", "rr..d"],
        &["", "dd", "ddd.r", "ddd.r", "d...r"],
        &["", "", "d...r", "d...r", "....r"],
    ])
}

pub fn fighter() -> Model {
    Model::mirrored(2.2, &[
        &["", "", "", ".....pw", ".....pp"],
        &["", "", "c", "p...pp", "pp..pp"],
        &["w", "cc", "cpp", "pppppd", "ppppd", "dod"],
        &["", "pp", "ppd", "dd..pp", "d...pp"],
        &["", "", "", ".....pw", ".....pp"],
    ])
}

pub fn turret() -> Model {
    Model::mirrored(2.3, &[
        &["", "", "r", "", ""],
        &["", "oo", "ooo", "oo", ""],
        &[".y", "oyo", "oooo", "oooo", "ooo"],
        &["", "ddd", "dddd", "dddd", "ddd"],
        &["gggg", "ggggg", "ggggg", "ggggg", "gggg"],
        &["gggg", "ggggg", "ggggg", "ggggg", "gggg"],
    ])
}

pub fn bomber() -> Model {
    Model::mirrored(2.4, &[
        &["", "", "", "b", "b", "b.....y"],
        &["", "", "cc", "bbb", "bbb...bb", "bb....bb"],
        &["yg", "ggg", "bbbbbgg", "bbbbbbbbb", "bbbbbbbbb", "bbbb..bbb", "d"],
        &["dr", "ddd..rr", "dddd.rr..r", "ddddddddd", "ddddddddd", "dd...oo..", "d"],
        &["", "dd", "dd", "dd...dd", "dd...dd"],
    ])
}

pub fn mine() -> Model {
    Model::build([9, 9, 9], 1.6, |x, d, z| {
        let far = (x * x + d * d + z * z).sqrt();
        let on_axis = [x, d, z].iter().filter(|value| value.abs() < 0.5).count() == 2;
        match () {
            _ if on_axis && far > 3.4 => Some('y'),
            _ if on_axis && far > 2.2 => Some('r'),
            _ if far < 3.0 => Some(if (x + d + z) as i32 % 2 == 0 { 'd' } else { 'g' }),
            _ => None,
        }
    })
}

/// An enemy shot: a bright star that stands out on every ground.
pub fn star() -> Model {
    Model::build([3, 3, 3], 1.25, |x, d, z| match (x.abs() + d.abs() + z.abs()) as i32 {
        0 => Some('w'),
        1 => Some('w'),
        2 => Some('p'),
        _ => None,
    })
}

fn drawing(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|row| row.to_string()).collect()
}

pub fn repair() -> Model {
    Model::plate(1.2, 3, &drawing(&["eeeeeee", "eeeweee", "eeeweee", "ewwwwwe", "eeeweee", "eeeweee", "eeeeeee"]))
}

pub fn power() -> Model {
    Model::plate(1.2, 3, &drawing(&["ccccccc", "ccwwwcc", "ccwccwc", "ccwwwcc", "ccwcccc", "ccwcccc", "ccccccc"]))
}

pub fn bomb() -> Model {
    Model::plate(1.2, 3, &drawing(&["ooooooo", "oowwwoo", "oowoowo", "oowwwoo", "oowoowo", "oowwwoo", "ooooooo"]))
}

/// A cloud, seen far away.
pub fn cloud(kind: usize, letter: char) -> Model {
    let bumps: &[[f32; 3]] = if kind == 0 { &[[-5.0, 0.0, 3.6], [0.0, 1.0, 5.0], [6.0, 0.0, 3.4]] } else { &[[-3.0, 0.0, 4.2], [4.0, 0.0, 3.0]] };
    Model::build([22, 7, 7], 1.0, |x, d, z| {
        let inside = bumps.iter().any(|&[cx, cz, r]| (x - cx).powi(2) + (d * 1.4).powi(2) + (z + 2.0 - cz).powi(2) < r * r);
        (inside && z > -2.5).then_some(letter)
    })
}

/// Mother ship of the green valley: a saucer.
fn saucer() -> Model {
    Model::build([27, 21, 11], 1.75, |x, d, z| {
        let flat = ((x / 13.4).powi(2) + (d / 10.4).powi(2)).sqrt();
        let dome = (x / 5.5).powi(2) + (d / 5.0).powi(2) + ((z - 1.0) / 4.3).powi(2) < 1.0;
        let belly = (x / 6.5).powi(2) + (d / 6.0).powi(2) + ((z + 1.0) / 4.3).powi(2) < 1.0;
        let rim = flat < 1.0 && z.abs() < 0.6 + (1.0 - flat) * 2.6;
        match () {
            _ if belly && z < -3.4 => Some('y'),
            _ if rim && z.abs() < 0.5 && flat > 0.86 => Some(if (x.abs() as i32) % 4 < 2 { 'y' } else { 'd' }),
            _ if rim => Some(if z < 0.0 { 'd' } else if (flat * 5.0) as i32 % 2 == 0 { 'g' } else { 'r' }),
            _ if dome && z > 0.0 => Some(if x.abs() < 0.6 { 'w' } else { 'c' }),
            _ if belly => Some('r'),
            _ => None,
        }
    })
}

/// Guardian of the canyon: a scarab with claws.
fn scarab() -> Model {
    Model::build([29, 17, 13], 1.75, |x, d, z| {
        let side = x.abs();
        let body = (x / 8.0).powi(2) + (d / 7.5).powi(2) + (z / 5.0).powi(2) < 1.0;
        let head = (x / 4.2).powi(2) + ((d - 6.0) / 2.6).powi(2) + ((z + 1.0) / 3.0).powi(2) < 1.0;
        let arm = side > 6.0 && side < 12.5 && (z + 1.0 - (side - 8.0) * 0.35).abs() < 1.2 && d.abs() < 2.0;
        let claw = side > 10.0 && side < 14.6 && d > -1.0 && d < 8.4 && (z - 0.5).abs() < 2.6 && !(d > 3.0 && (z - 0.5).abs() < 0.8);
        let horn = side < 1.0 && z > 0.0 && z < 6.5 && d > 5.0 && d < 7.0;
        match () {
            _ if head && d > 6.4 && side > 1.6 && side < 3.4 && z.abs() < 0.6 => Some('y'),
            _ if horn => Some('y'),
            _ if head => Some('d'),
            _ if claw => Some(if d > 6.0 { 'w' } else { 'p' }),
            _ if arm => Some('d'),
            _ if body && (side < 0.6 && z > 0.0) => Some('d'),
            _ if body && z > -0.5 => Some(if (d + 20.0) as i32 % 4 == 0 { 'c' } else { 'b' }),
            _ if body => Some('d'),
            _ => None,
        }
    })
}

/// Master of the ember peaks: a skull.
fn skull() -> Model {
    Model::build([21, 17, 23], 1.8, |x, d, z| {
        let side = x.abs();
        let cranium = (x / 10.4).powi(2) + (d / 8.4).powi(2) + ((z - 3.5) / 8.2).powi(2) < 1.0;
        let cheeks = side < 7.6 && d > -3.0 && d < 7.0 && z > -5.0 && z < 1.0;
        let jaw = side < 5.6 && d > -1.0 && d < 7.0 && z > -11.5 && z < -4.0;
        let eye = (side - 4.3).powi(2) + (z - 1.5).powi(2) < 7.0;
        let nose = side < 1.6 - (z + 2.0) * 0.5 && z > -4.0 && z < -0.5;
        let gap = z < -5.0 && z > -9.5 && (side as i32 % 2 == 1 || (z + 7.0).abs() < 0.6);
        let front = d > 2.5;
        match () {
            _ if !(cranium || cheeks || jaw) => None,
            _ if eye && d > 4.0 => None,
            _ if eye && front => Some(if (side - 4.3).powi(2) + (z - 1.5).powi(2) < 2.4 { 'y' } else { 'r' }),
            _ if nose && d > 4.5 => None,
            _ if nose && front => Some('d'),
            _ if jaw && gap && d > 5.0 => None,
            _ if jaw && gap && d > 3.0 => Some('d'),
            _ if cranium && z > 6.0 && side < 0.6 => Some('r'),
            _ if z < -9.5 => Some('g'),
            _ => Some('w'),
        }
    })
}

pub fn boss(stage: usize) -> Model {
    match stage {
        0 => saucer(),
        1 => scarab(),
        _ => skull(),
    }
}

/// A word made of cubes, for the titles.
pub fn word(message: &str, letter: char) -> Model {
    let mut rows = vec![String::new(); 5];
    for (index, symbol) in message.chars().enumerate() {
        let glyph = match symbol {
            'A' => [".##.", "#..#", "####", "#..#", "#..#"],
            'C' => [".###", "#...", "#...", "#...", ".###"],
            'E' => ["####", "#...", "###.", "#...", "####"],
            'G' => [".###", "#...", "#.##", "#..#", ".###"],
            'I' => ["###", ".#.", ".#.", ".#.", "###"],
            'K' => ["#..#", "#.#.", "##..", "#.#.", "#..#"],
            'L' => ["#...", "#...", "#...", "#...", "####"],
            'M' => ["#...#", "##.##", "#.#.#", "#...#", "#...#"],
            'O' => [".##.", "#..#", "#..#", "#..#", ".##."],
            'R' => ["###.", "#..#", "###.", "#.#.", "#..#"],
            'S' => [".###", "#...", ".##.", "...#", "###."],
            'T' => ["###", ".#.", ".#.", ".#.", ".#."],
            'V' => ["#...#", "#...#", ".#.#.", ".#.#.", "..#.."],
            'X' => ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"],
            'Y' => ["#.#", "#.#", ".#.", ".#.", ".#."],
            _ => ["..", "..", "..", "..", ".."],
        };
        for (row, line) in rows.iter_mut().zip(glyph) {
            if index > 0 {
                row.push('.');
            }
            row.push_str(&line.replace('#', &letter.to_string()));
        }
    }
    Model::plate(1.0, 2, &rows)
}
