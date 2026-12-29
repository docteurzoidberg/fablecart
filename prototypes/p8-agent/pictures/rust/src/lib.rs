//! Pictures described by files: sheets, animations, a font, palettes, color lists and maps.
//! The TypeScript version shows exactly the same pictures, from the same files.
use cart_sdk::*;

const GROUND: f32 = 208.0;
const COLORS: [Option<&str>; 3] = [None, Some("blue"), Some("green")];

#[derive(Default)]
struct Pictures {
    x: i32,
    y: f32,
    speed_y: f32,
    left: bool,
    jumped_at: i32,
    night: bool,
    cave: bool,
    width: i32,
    slimes: Vec<i32>,
}

impl Pictures {
    fn enter(&mut self, place: &str) {
        self.cave = place == "cave";
        if self.cave {
            load_sprites("cave.sprites.txt");
        }
        let (columns, _) = show_map(1, place);
        self.width = if self.cave { columns * 8 } else { columns * 16 };
        if !self.cave {
            unload_sprites("cave.sprites.txt");
        }
        use_palette(if self.cave { "cave" } else if self.night { "night" } else { "day" });
        self.x = 40;
    }
}

impl Game for Pictures {
    fn new() -> Self {
        load_sounds(include_str!("../../game/sounds.txt"));
        load_sprites("sprites.txt");
        load_sprites("cave.sprites.txt");
        // Where the map has an S.
        let slimes = map_cells("village", 'S').into_iter().map(|(column, _)| column * 16 + 8).collect();
        let mut game = Self { y: GROUND, slimes, ..Default::default() };
        game.enter("village");
        game
    }

    fn update(&mut self) {
        let moving = button(Button::Left) || button(Button::Right);
        if moving {
            self.left = button(Button::Left);
            self.x = (self.x + if self.left { -2 } else { 2 }).clamp(8, self.width - 8);
        }
        if button_pressed(Button::A) && self.y == GROUND {
            self.speed_y = -5.0;
            self.jumped_at = frame();
            play_sound("jump", SoundOptions::default());
        }
        if self.y < GROUND || self.speed_y < 0.0 {
            self.speed_y += 0.25;
        }
        self.y = GROUND.min(self.y + self.speed_y);
        if self.y == GROUND {
            self.speed_y = 0.0;
        }
        if button_pressed(Button::B) && !self.cave {
            self.night = !self.night;
            use_palette(if self.night { "night" } else { "day" });
        }
        if button_pressed(Button::Start) {
            self.enter(if self.cave { "village" } else { "cave" });
        }

        let camera = (self.x - 160).clamp(0, self.width - 320);
        let y = self.y.floor() as i32;
        clear(0);
        scroll(1, camera, 0);
        for (start, colors) in self.slimes.iter().zip(COLORS).filter(|_| !self.cave) {
            // In halves of a pixel.
            let at = start * 2 + (frame() % 200 - 100).abs();
            let touched = (at - self.x * 2).abs() < 28 && self.y > GROUND - 12.0;
            let colors = if touched { Some("hurt") } else { colors };
            let options = SpriteOptions { origin: Some(Origin::Bottom), colors, flip_x: self.left, ..Default::default() };
            sprite_with("slime.move", at.div_euclid(2) - camera, GROUND as i32, options);
        }
        let picture = if self.y < GROUND { "hero.jump" } else if moving { "hero.walk" } else { "hero" };
        let options = SpriteOptions { origin: Some(Origin::Bottom), flip_x: self.left, since: self.jumped_at, ..Default::default() };
        sprite_with(picture, self.x - camera, y, options);
        if !self.cave {
            // The flower turns around its foot.
            let options = SpriteOptions { origin: Some(Origin::Bottom), angle: frame() as f32 * 2.0, zoom: 2.0, ..Default::default() };
            sprite_with(image("village.flower", 0), 300, 40, options);
        }

        draw_to(WINDOW);
        clear(0);
        text_with(if self.cave { "CAVE" } else if self.night { "NIGHT" } else { "DAY" }, 8, 8, -1, "title");
        text("Arrows: walk   X: jump   C: day or night   Enter: cave", 8, 224, 2);
        if !self.cave && tile(1, self.x / 16, 12) == image("village.flower", 0) {
            text("What a nice flower!", self.x - camera - 38, y - 32, 2);
        }
        watch("x", self.x);
        watch("cave", self.cave);
    }
}

game!(Pictures);
