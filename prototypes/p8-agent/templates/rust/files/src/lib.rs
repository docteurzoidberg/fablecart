//! A starting point: something to move, a sound, a value to watch. Replace it with the game.

use cart_sdk::*;

const PALETTE: [i32; 9] = [0x000000, 0x1a1c2c, 0x5d275d, 0xb13e53, 0xef7d57, 0xffcd75, 0xf4f4f4, 0x38b764, 0x257179];
const HERO: i32 = 0;
const GROUND: f32 = 200.0;
// The hero is 8x8, zoomed twice around its center: it covers 4 more pixels on each side.
const FLOOR: f32 = GROUND - 12.0;

struct MyGame {
    x: f32,
    y: f32,
    speed: f32,
    jumps: u32,
}

game!(MyGame);

impl Game for MyGame {
    fn new() -> Self {
        for (index, rgb) in PALETTE.into_iter().enumerate() {
            set_color(index as i32, rgb);
        }
        load_image(HERO, &[
            "..5555..",
            ".555555.",
            ".516615.",
            ".555555.",
            "..4444..",
            ".444444.",
            "..3..3..",
            ".33..33.",
        ]);
        load_sounds(include_str!("sounds.txt"));
        // The background keeps its content: it is painted once.
        clear(1);
        rect(0, GROUND as i32, 320, 40, 8);
        rect(0, GROUND as i32, 320, 2, 7);
        Self { x: 152.0, y: FLOOR, speed: 0.0, jumps: 0 }
    }

    fn update(&mut self) {
        let direction = i32::from(button(Button::Right)) - i32::from(button(Button::Left));
        self.x = (self.x + direction as f32 * 2.0).clamp(4.0, 308.0);
        if button_pressed(Button::A) && self.y == FLOOR {
            self.speed = -4.0;
            self.jumps += 1;
            play_sound("jump", SoundOptions::default());
        }
        self.speed += 0.2;
        self.y = (self.y + self.speed).min(FLOOR);

        sprite_with(HERO, self.x as i32, self.y as i32, SpriteOptions { zoom: 2.0, ..Default::default() });
        draw_to(WINDOW);
        clear(0);
        text(&format!("JUMPS {}", self.jumps), 4, 4, 6);
        text("ARROWS: MOVE   X: JUMP", 116, 120, 6);

        watch("x", self.x);
        watch("jumps", self.jumps);
    }
}
