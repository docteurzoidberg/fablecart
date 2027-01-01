//! The same balloon flight as `../voxel-ts/main.ts`, line for line, with the same library file.

#[path = "../../../../libraries/voxel/rust/voxel.rs"]
mod voxel;

use cart_sdk::*;
use std::cell::RefCell;
use voxel::{blocks, draw, height, landscape, project, scale, screen_x, screen_y};

const LAND: i32 = 1;
const BALLOON: i32 = 0;
const PLANE: i32 = 1;
const SKY: i32 = 100;
const BLACK: i32 = 1;
const WHITE: i32 = 2;
const RED: i32 = 3;
const YELLOW: i32 = 4;

struct Balloon {
    x: f64,
    y: f64,
    taken: bool,
}

struct Game {
    x: f64,
    y: f64,
    z: f64,
    angle: f64,
    tilt: f64,
    lean: f64,
    score: usize,
    cubes: bool,
    balloons: Vec<Balloon>,
}

thread_local! {
    static GAME: RefCell<Game> = const {
        RefCell::new(Game { x: 128.0, y: 128.0, z: 60.0, angle: 0.0, tilt: 0.0, lean: 0.0, score: 0, cubes: true, balloons: Vec::new() })
    };
}

fn radians(degrees: f64) -> f64 {
    degrees * std::f64::consts::PI / 180.0
}

fn pushed(plus: Button, minus: Button) -> f64 {
    f64::from(u8::from(button(plus))) - f64::from(u8::from(button(minus)))
}

/// Sprites are placed like in TypeScript, where numbers are rounded down.
fn show(image: i32, x: f64, y: f64, priority: i32, angle: f64, zoom: f64) {
    sprite_with(image, x.floor() as i32, y.floor() as i32, SpriteOptions { priority, angle: angle as f32, zoom: zoom as f32, ..Default::default() });
}

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    report_panics();
    for (i, rgb) in [0x101018, 0xffffff, 0xd83a4a, 0xffd24a, 0xa02030].into_iter().enumerate() {
        set_color(BLACK + i as i32, rgb);
    }
    load_image(BALLOON, &["..3333..", ".332333.", "33233335", "33233335", "33333355", ".333355.", "..3355..", "...55...", "...11...", "...44..."]);
    load_image(PLANE, &[
        "...........22...........", "...........22...........", "..........2222..........", "222222222222222222222222", "333333332222223333333333",
        ".........222222.........", "..........2222..........", ".......3333333333.......",
    ]);
    for line in 0..240 {
        let step = (line >> 2).min(31);
        set_color(SKY + step, (70 + step * 5) << 16 | (130 + step * 3) << 8 | (215 + step));
        rect(0, line, 320, 1, SKY + step);
    }
    landscape(7, 40);
    blocks(4);
    plane_bitmap(LAND);
    GAME.with_borrow_mut(|game| {
        for i in 0..12 {
            let (turn, radius) = (radians(f64::from(i * 30)), f64::from(60 + (i % 3) * 25));
            game.balloons.push(Balloon { x: 128.0 + turn.sin() * radius, y: 128.0 - turn.cos() * radius, taken: false });
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn update() {
    GAME.with_borrow_mut(Game::update);
}

impl Game {
    fn update(&mut self) {
        if button_pressed(Button::B) {
            self.cubes = !self.cubes;
            blocks(if self.cubes { 4 } else { 0 });
        }
        self.lean += (pushed(Button::Right, Button::Left) - self.lean) * 0.1;
        self.tilt += (pushed(Button::Down, Button::Up) - self.tilt) * 0.1;
        self.angle += self.lean * 1.5;
        let speed = if button(Button::A) { 1.2 } else { 0.6 };
        self.x += radians(self.angle).sin() * speed;
        self.y -= radians(self.angle).cos() * speed;
        let ground = f64::from(height(self.x as f32, self.y as f32));
        self.z = (self.z + self.tilt * 0.6).max(ground + 6.0).min(90.0);

        draw_to(LAND);
        draw(self.x as f32, self.y as f32, self.z as f32, self.angle as f32, (90.0 + self.tilt * 30.0) as f32, 220.0);

        for balloon in self.balloons.iter_mut().filter(|b| !b.taken) {
            let ground = f64::from(height(balloon.x as f32, balloon.y as f32));
            let top = ground + 14.0 + (f64::from(frame()) / 30.0 + balloon.x).sin() * 2.0;
            if project(balloon.x as f32, balloon.y as f32, top as f32) == 0 {
                continue;
            }
            let (x, y, size) = (f64::from(screen_x()), f64::from(screen_y()), f64::from(scale()));
            if size > 8.0 && (x - 160.0).abs() < 90.0 && (y - 140.0).abs() < 90.0 {
                balloon.taken = true;
                self.score += 1;
            } else {
                show(BALLOON, x - 4.0, y - 5.0, LAND, 0.0, size * 0.8);
            }
        }
        show(PLANE, 148.0, 150.0 - self.tilt * 10.0, 3, self.lean * 25.0, 1.5);

        draw_to(WINDOW);
        clear(0);
        rect(0, 0, 320, 9, BLACK);
        text(&format!("BALLOONS {}/{}", self.score, self.balloons.len()), 4, 2, YELLOW);
        text(&format!("ALTITUDE {}", (self.z + 0.5).floor()), 90, 2, WHITE);
        let other = if self.cubes { "SMOOTH" } else { "CUBES" };
        text(&format!("X FASTER  C {other}"), 236, 2, if self.score == self.balloons.len() { RED } else { WHITE });
    }
}
