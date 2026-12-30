//! Small shooter used to compare hosts. It relies on floats, `sin` and random
//! numbers on purpose: these are the usual causes of diverging replays.

use cart_sdk::*;
use std::cell::RefCell;

const SHIP: i32 = 0;
const ROCK: i32 = 1;
const BLACK: i32 = 0;
const WHITE: i32 = 7;

struct Rock {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
}

struct Game {
    x: f32,
    velocity: f32,
    shots: Vec<(f32, f32)>,
    rocks: Vec<Rock>,
    stars: Vec<(f32, f32, f32)>,
    score: u32,
    lives: u32,
    invincible: u32,
}

impl Game {
    fn new() -> Self {
        Self {
            x: 152.0,
            velocity: 0.0,
            shots: Vec::new(),
            rocks: Vec::new(),
            stars: (0..80)
                .map(|_| (random(320) as f32, random(240) as f32, 0.3 + random(100) as f32 / 60.0))
                .collect(),
            score: 0,
            lives: 3,
            invincible: 0,
        }
    }

    fn update(&mut self) {
        if self.lives == 0 {
            if button_pressed(Button::Start) {
                *self = Self::new();
                play_music("theme");
            }
            return;
        }
        let push = f32::from(u8::from(button(Button::Right))) - f32::from(u8::from(button(Button::Left)));
        self.velocity = (self.velocity + push * 0.4) * 0.9;
        self.x = (self.x + self.velocity).clamp(0.0, 304.0);
        if button_pressed(Button::A) {
            self.shots.push((self.x + 7.0, 208.0));
            play_sound("shoot", from(self.x));
        }
        self.shots.retain_mut(|shot| {
            shot.1 -= 4.5;
            shot.1 > -6.0
        });
        if frame() % 24 == 0 {
            self.rocks.push(Rock {
                x: 20.0 + random(270) as f32,
                y: -16.0,
                speed: 0.8 + random(100) as f32 / 80.0,
                phase: random(628) as f32 / 100.0,
            });
        }
        for star in &mut self.stars {
            star.1 = (star.1 + star.2) % 240.0;
        }
        self.invincible = self.invincible.saturating_sub(1);
        let mut hit = false;
        let (shots, ship_x, score) = (&mut self.shots, self.x, &mut self.score);
        self.rocks.retain_mut(|rock| {
            rock.y += rock.speed;
            rock.phase += 0.05;
            rock.x += rock.phase.sin() * 0.8;
            if let Some(i) = shots.iter().position(|s| distance(*s, (rock.x + 8.0, rock.y + 8.0)) < 9.0) {
                shots.swap_remove(i);
                *score += 10;
                play_sound("explosion", from(rock.x));
                return false;
            }
            if distance((ship_x + 8.0, 216.0), (rock.x + 8.0, rock.y + 8.0)) < 13.0 {
                hit = true;
                return false;
            }
            rock.y < 240.0
        });
        if hit && self.invincible == 0 {
            self.lives -= 1;
            self.invincible = 60;
            play_sound("hurt", SoundOptions::default());
            if self.lives == 0 {
                stop_music();
            }
            log(&format!("ship hit at frame {}, {} lives left", frame(), self.lives));
        }
    }

    fn draw(&self) {
        clear(BLACK);
        for star in &self.stars {
            rect(star.0 as i32, star.1 as i32, 1, 1, if star.2 > 1.2 { WHITE } else { 6 });
        }
        for rock in &self.rocks {
            sprite(ROCK, rock.x as i32, rock.y as i32, (rock.phase as i32) & 3);
        }
        for shot in &self.shots {
            rect(shot.0 as i32, shot.1 as i32, 2, 6, 4);
        }
        if self.invincible % 8 < 4 {
            sprite(SHIP, self.x as i32, 208, 0);
        }
        draw_to(WINDOW);
        clear(0);
        text(&format!("SCORE {:05}", self.score), 4, 4, WHITE);
        text(&format!("LIVES {}", self.lives), 288, 4, WHITE);
        if self.lives == 0 {
            text("GAME OVER - PRESS START", 114, 116, 3);
        }
    }
}

/// Sounds come from where things are.
fn from(x: f32) -> SoundOptions {
    SoundOptions { pan: Some(((x - 152.0) / 2.5) as i32), ..Default::default() }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

thread_local!(static GAME: RefCell<Option<Game>> = const { RefCell::new(None) });

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    report_panics();
    for (index, rgb) in [0x0a0a18, 0x3b5dc9, 0x73eff7, 0xb13e53, 0xffcd75, 0x5d4a45, 0x566c86, 0xf4f4f4, 0x8d7468]
        .into_iter()
        .enumerate()
    {
        set_color(index as i32, rgb);
    }
    load_image(SHIP, &[
        ".......77.......",
        ".......77.......",
        "......7777......",
        "......7227......",
        "......7227......",
        ".....772277.....",
        ".....711117.....",
        "....77111177....",
        "....71111117....",
        "3..7711111177..3",
        "7.771111111177.7",
        "7771111771111777",
        "7711177..7711177",
        "777733....337777",
        "..4433....3344..",
        "...44......44...",
    ]);
    load_image(ROCK, &[
        ".....55555......",
        "...558888855....",
        "..58888888885...",
        ".5888558888885..",
        ".5885555888885..",
        "588855558888885.",
        "588885588888885.",
        "5888888888558885",
        "5888888885555885",
        "5888888885555885",
        ".588558888558885",
        ".58855888888885.",
        "..588888888885..",
        "...5588888855...",
        ".....555555.....",
        "................",
    ]);
    GAME.set(Some(Game::new()));
    load_sounds(include_str!("../../../../../prototypes/p3-typescript/game/shooter/sounds.txt"));
    play_music("theme");
    log("shooter ready");
}

#[unsafe(no_mangle)]
pub extern "C" fn update() {
    GAME.with_borrow_mut(|game| {
        let game = game.as_mut().expect("init runs first");
        game.update();
        game.draw();
    });
}
