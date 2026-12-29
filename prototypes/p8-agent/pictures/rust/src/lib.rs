//! Pictures described by files: sheets, animations, a font, palettes, color lists, named colors and maps.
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
    /// Parts of the night in the colors, out of 32.
    dark: i32,
    white: i32,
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
        if self.cave {
            use_palette("cave");
        } else {
            mix_palettes("day", "night", self.dark as f32 / 32.0);
        }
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
        let mut game = Self { y: GROUND, slimes, white: color("white"), ..Default::default() };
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
        }
        if !self.cave && self.dark != i32::from(self.night) * 32 {
            self.dark += if self.night { 1 } else { -1 };
            mix_palettes("day", "night", self.dark as f32 / 32.0);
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
        let title = if self.cave { "CAVE" } else if self.night { "NIGHT" } else { "DAY" };
        let colors = if self.night { None } else { Some("gold") };
        text_with(title, 8, 8, -1, TextOptions { font: Some("title"), zoom: 2, colors });
        let place = if self.cave { "UNDER THE VILLAGE" } else { "THE VILLAGE" };
        text_with(place, 8, 28, self.white, TextOptions { zoom: 2, ..Default::default() });
        let (width, _) = image_size("hud.heart");
        for i in 0..3 {
            sprite_with("hud.heart", 312 - (width + 2) * i, 8, SpriteOptions { origin: Some(Origin::TopRight), priority: WINDOW, ..Default::default() });
        }
        let sky = if self.night { "hud.moon" } else { "hud.sun" };
        sprite_with(sky, 270, 13, SpriteOptions { origin: Some(Origin::Center), priority: WINDOW, ..Default::default() });
        let above = self.y - 20.0 + (frame() % 32) as f32 / 8.0;
        let options = SpriteOptions { origin: Some(Origin::Center), flip_y: true, ..Default::default() };
        sprite_with("signs.arrow", self.x - camera, above.floor() as i32, options);
        text("Arrows: walk   X: jump   C: day or night   Enter: cave", 8, 224, self.white);
        if !self.cave && tile(1, self.x / 16, 12) == image("village.flower", 0) {
            sprite_with("signs.bubble", self.x - camera + 8, y - 24, SpriteOptions { origin: Some(Origin::BottomLeft), ..Default::default() });
            text("Ah!", self.x - camera + 11, y - 30, 1);
        }
        watch("x", self.x);
        watch("cave", self.cave);
    }
}

game!(Pictures);
