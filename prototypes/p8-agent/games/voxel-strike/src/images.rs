//! Numbers of the images, and those painted once when the game starts.

use crate::models::{self, Model, Painter, basis};
use crate::palette;
use crate::world::MATERIALS;
use cart_sdk::{SpriteOptions, load_pixels, sprite_with};
use std::cell::Cell;

pub const SHADOW: i32 = 0;
const AIM: i32 = 1;
const AIM_LOCKED: i32 = 2;
pub const CLOUDS: i32 = 3;
pub const STARS: i32 = 10;
const CUBES: i32 = 20;
pub const PLAYER: i32 = 200;
pub const WORDS: i32 = 201;
pub const ENEMIES: i32 = 210;

/// Pictures of a turning cube or star.
pub const TURNS: i32 = 8;
/// Size of one unit of the world in the pictures of cubes and stars.
pub const CUBE_SCALE: f32 = 12.0;
pub const STAR_SCALE: f32 = 5.0;
pub const SHADOW_SIZE: (i32, i32) = (32, 10);
const AIM_SIZE: i32 = 5;
/// Every picture of a cube, or of a star, has the same size: sprites turn around their center.
pub const CUBE_SIZE: (i32, i32) = (24, 24);
pub const STAR_SIZE: (i32, i32) = (34, 34);

thread_local!(static CLOUD_SIZES: Cell<[(i32, i32); 2]> = const { Cell::new([(0, 0); 2]) });

pub fn cloud_size(index: i32) -> (i32, i32) {
    CLOUD_SIZES.get()[index as usize]
}

/// Picture of a cube of one material, at one moment of its rotation.
pub fn cube(material: u8, turn: i32) -> i32 {
    CUBES + material as i32 * TURNS + turn.rem_euclid(TURNS)
}

/// Shows an image around a point.
pub fn centered(image: i32, (width, height): (i32, i32), x: f32, y: f32, zoom: f32) {
    if x > -60.0 && x < 380.0 && y > -60.0 && y < 300.0 {
        sprite_with(image, (x - width as f32 / 2.0).round() as i32, (y - height as f32 / 2.0).round() as i32, SpriteOptions { zoom, ..Default::default() });
    }
}

/// Shows the four corners of the sight, `half` pixels away from a point.
pub fn aim(locked: bool, x: f32, y: f32, half: f32) {
    let image = if locked { AIM_LOCKED } else { AIM };
    for (flip_x, flip_y) in [(false, false), (true, false), (false, true), (true, true)] {
        let edge = |middle: f32, far: bool| (if far { middle + half - AIM_SIZE as f32 } else { middle - half }).round() as i32;
        sprite_with(image, edge(x, flip_x), edge(y, flip_y), SpriteOptions { flip_x, flip_y, ..Default::default() });
    }
}

pub fn load(painter: &mut Painter) {
    // The shadow lets one pixel out of two through.
    let (width, height) = SHADOW_SIZE;
    let mut pixels = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let (across, down) = ((x as f32 + 0.5) / width as f32 * 2.0 - 1.0, (y as f32 + 0.5) / height as f32 * 2.0 - 1.0);
            pixels.push(if across * across + down * down < 1.0 && (x + y) % 2 == 0 { palette::BLACK as u8 } else { 0 });
        }
    }
    load_pixels(SHADOW, width, height, &pixels);
    // One corner of the sight, flipped for the others. White when it aims at nothing, yellow around a target.
    for (image, color) in [(AIM, "4"), (AIM_LOCKED, "5")] {
        let rows = ["11111", "1###1", "1#111", "1#1..", "111.."].map(|row| row.replace('#', color));
        cart_sdk::load_image(image, &rows.each_ref().map(|row| row.as_str()));
    }
    let mut sizes = [(0, 0); 2];
    for (index, size) in sizes.iter_mut().enumerate() {
        // White clouds, then the dark smoke of the volcanoes.
        for (group, letter) in ['w', 'd'].into_iter().enumerate() {
            let image = CLOUDS + (group * 2 + index) as i32;
            let (width, height, _) = painter.paint(image, &models::cloud(index, letter), &basis(20.0, 8.0, 0.0), 3.4, [0.0, 0.0], false);
            *size = (width, height);
        }
    }
    CLOUD_SIZES.set(sizes);

    let star = models::star();
    for turn in 0..TURNS {
        let angle = turn as f32 * 90.0 / TURNS as f32;
        painter.paint_square(STARS + turn, &star, &basis(angle, angle, 15.0), STAR_SCALE, STAR_SIZE.0);
        for material in 0..MATERIALS {
            let letter = palette::MATERIALS[material as usize].0 as char;
            let model = Model::build([1, 1, 1], 1.0, |_, _, _| Some(letter));
            painter.paint_square(cube(material as u8, turn), &model, &basis(20.0 + angle, 22.0, angle), CUBE_SCALE, CUBE_SIZE.0);
        }
    }
}
