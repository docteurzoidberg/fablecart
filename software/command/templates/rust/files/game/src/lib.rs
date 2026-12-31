//! A starting point: something to move, a sound, a value to watch. Replace it with the game.

use cart_sdk::*;

const GROUND: f32 = 200.0;

struct MyGame {
    // The feet of the hero.
    x: f32,
    y: f32,
    speed: f32,
    left: bool,
    jumps: u32,
    jumped_at: i32,
}

game!(MyGame);

impl Game for MyGame {
    fn new() -> Self {
        load_sprites("sprites.txt");
        load_sounds(include_str!("../sounds.txt"));
        use_palette("day");
        // The background keeps its content: it is painted once.
        clear(5);
        rect(0, GROUND as i32, 320, 40, 6);
        rect(0, GROUND as i32, 320, 4, 3);
        Self { x: 160.0, y: GROUND, speed: 0.0, left: false, jumps: 0, jumped_at: 0 }
    }

    fn update(&mut self) {
        let direction = i32::from(button(Button::Right)) - i32::from(button(Button::Left));
        if direction != 0 {
            self.left = direction < 0;
        }
        self.x = (self.x + direction as f32 * 2.0).clamp(8.0, 312.0);
        if button_pressed(Button::A) && self.y == GROUND {
            self.speed = -4.0;
            self.jumps += 1;
            self.jumped_at = frame();
            play_sound("jump", SoundOptions::default());
        }
        self.speed += 0.2;
        self.y = (self.y + self.speed).min(GROUND);

        let picture = if self.y < GROUND { "hero.jump" } else if direction != 0 { "hero.walk" } else { "hero" };
        let options = SpriteOptions { origin: Some(Origin::Bottom), flip_x: self.left, since: self.jumped_at, ..Default::default() };
        sprite_with(picture, self.x as i32, self.y as i32, options);
        draw_to(WINDOW);
        clear(0);
        text(&format!("Jumps: {}", self.jumps), 4, 4, 1);
        // The names that this player reads: keys, or buttons of their gamepad.
        let help = format!("{}: move   {}: jump", cross_name(1), button_name(Button::A));
        text(&help, 160 - help.len() as i32 * 2, 120, 1);

        watch("x", self.x);
        watch("jumps", self.jumps);
    }
}
