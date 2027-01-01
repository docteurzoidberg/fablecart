//! The mouse: where it is, how it moves, whether the game holds it, and the cursor that the console draws.
//!
//! Its buttons are two more buttons of player 1. A game that asks to hold the mouse (`capture_mouse`) gets its movement
//! without any border, and no cursor. The host decides when: a page needs a click of the player, and can lose it.

use crate::{Console, HEIGHT, Origin, Sprite, WIDTH, WINDOW, card::CARD, Place, draw_sprite, state::Reader};

/// Left and right buttons, after the 12 of the gamepad.
pub const CLICK: u32 = 12;
pub const RIGHT_CLICK: u32 = 13;
/// Position of a mouse that has not moved yet: over nothing.
const NOWHERE: (i32, i32) = (-1, -1);
/// A movement larger than this is a mistake.
const MAX_MOTION: i32 = 10_000;
const MAX_NAME: usize = 256;

/// `X` is dark, `o` is light. The point is the top left corner.
const ARROW: [&[u8]; 11] = [
    b"X.......", b"XX......", b"XoX.....", b"XooX....", b"XoooX...", b"XooooX..", b"XoooooX.", b"XoooXXXX", b"XoXoX...", b"XX.XoX..", b"....XX..",
];

/// What the host knows of the mouse when a frame begins.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MouseInput {
    /// In pixels of the console. Nothing when it has not changed.
    pub position: Option<(i32, i32)>,
    /// Movement since the last frame, for a game that holds the mouse.
    pub motion: (i32, i32),
    /// The host can give the mouse to a game that asks for it.
    pub available: bool,
}

/// The cursor of a finished frame.
pub(crate) enum Shown {
    Picture(Sprite),
    Arrow(i32, i32),
}

#[derive(Clone, Debug, Default, PartialEq)]
enum Cursor {
    #[default]
    Arrow,
    Hidden,
    /// An image or an animation of a sprite file, the frame where it started, and its origin as in `sprite_full`.
    Picture { name: String, since: u32, origin: [i32; 3] },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mouse {
    /// `cart.txt` exists, and does not say `mouse=yes`.
    pub refused: bool,
    next: MouseInput,
    position: (i32, i32),
    motion: (i32, i32),
    wanted: bool,
    captured: bool,
    cursor: Cursor,
}

impl Default for Mouse {
    fn default() -> Self {
        Self { refused: false, next: MouseInput::default(), position: NOWHERE, motion: (0, 0), wanted: false, captured: false, cursor: Cursor::Arrow }
    }
}

impl Mouse {
    /// Returns what is wrong with the scripted inputs, if anything.
    pub fn begin_frame(&mut self) -> Option<&'static str> {
        let input = std::mem::take(&mut self.next);
        self.motion = (0, 0);
        self.captured = false;
        if self.refused {
            return (input.position.is_some() || input.motion != (0, 0)).then_some("the game has no mouse, cart.txt needs the line mouse=yes");
        }
        self.captured = self.wanted && input.available;
        if self.captured {
            let bound = |v: i32| v.clamp(-MAX_MOTION, MAX_MOTION);
            self.motion = (bound(input.motion.0), bound(input.motion.1));
        } else if let Some((x, y)) = input.position {
            let new = (x.clamp(0, WIDTH as i32 - 1), y.clamp(0, HEIGHT as i32 - 1));
            if self.position != NOWHERE {
                self.motion = (new.0 - self.position.0, new.1 - self.position.1);
            }
            self.position = new;
        }
        (input.motion != (0, 0) && !self.wanted).then_some("`move` does nothing, the game does not hold the mouse: use `mouse x,y`")
    }

    /// Everything that the next frame needs: the movement and the capture are given again with each frame.
    pub fn write(&self, out: &mut Vec<u8>) {
        let (kind, name, since, origin) = match &self.cursor {
            Cursor::Arrow => (0, "", 0, [0; 3]),
            Cursor::Hidden => (1, "", 0, [0; 3]),
            Cursor::Picture { name, since, origin } => (2, name.as_str(), *since, *origin),
        };
        out.extend([self.position.0, self.position.1, i32::from(self.wanted), kind, since as i32].iter().flat_map(|v| v.to_le_bytes()));
        out.extend(origin.iter().flat_map(|v| v.to_le_bytes()));
        out.extend((name.len() as u32).to_le_bytes());
        out.extend(name.as_bytes());
    }

    pub fn read(reader: &mut Reader<'_>) -> Option<Self> {
        let mut number = || reader.u32().map(|v| v as i32);
        let position = (number()?, number()?);
        let inside = (0..WIDTH as i32).contains(&position.0) && (0..HEIGHT as i32).contains(&position.1);
        if !inside && position != NOWHERE {
            return None;
        }
        let wanted = number()? != 0;
        let (kind, since) = (number()?, number()? as u32);
        let origin = [number()?, number()?, number()?];
        let len = number()? as u32 as usize;
        let name = String::from_utf8(reader.take(if len <= MAX_NAME { len } else { return None })?.to_vec()).ok()?;
        let cursor = match kind {
            0 => Cursor::Arrow,
            1 => Cursor::Hidden,
            2 => Cursor::Picture { name, since, origin },
            _ => return None,
        };
        Some(Self { position, wanted, cursor, ..Self::default() })
    }
}

impl Console {
    // ---- host side ------------------------------------------------------

    /// Gives the mouse of the frame about to run. Call it before `begin_frame`.
    pub fn insert_mouse(&mut self, input: MouseInput) {
        self.mouse.next = input;
    }

    /// The game asks to hold the mouse.
    pub fn wants_mouse(&self) -> bool {
        self.mouse.wanted && !self.mouse.refused
    }

    /// Decides what the cursor shows in the frame that ends, and counts its work.
    pub(crate) fn place_cursor(&mut self) {
        self.cursor = None;
        let (x, y) = self.mouse.position;
        if self.mouse.refused || self.mouse.position == NOWHERE || self.mouse.captured || self.mouse.cursor == Cursor::Hidden {
            return;
        }
        if let Cursor::Picture { name, since, origin } = self.mouse.cursor.clone() {
            match self.library.animated(&name, self.turns_since(since.into())) {
                Ok(image) => {
                    if let Ok(image) = usize::try_from(image) {
                        let origin = Origin::new(origin[0], origin[1], origin[2]);
                        let sprite = Sprite { image, x, y, flags: 0, priority: WINDOW, angle: 0.0, zoom: 1.0, origin, colors: None };
                        let place = Place::new(&self.images[image], &sprite);
                        self.count(place.kind, place.points);
                        self.cursor = Some(Shown::Picture(sprite));
                    }
                    return;
                }
                // Its file was unloaded: the player still needs to see where they are.
                Err(message) => self.warn(&format!("cursor: {message}")),
            }
        }
        self.cursor = Some(Shown::Arrow(x, y));
    }

    /// Above everything else, on the finished picture.
    pub(crate) fn draw_cursor(&mut self) {
        let (x, y) = match &self.cursor {
            None => return,
            Some(Shown::Picture(sprite)) => return draw_sprite(&mut self.screen, &self.images[sprite.image], sprite),
            Some(Shown::Arrow(x, y)) => (*x, *y),
        };
        // The arrow has the colors of the game, whatever its palette is.
        let light = |color: &u32| (color >> 16 & 255) * 3 + (color >> 8 & 255) * 6 + (color & 255);
        let entry = |found: Option<(usize, &u32)>| found.map_or(0, |(index, _)| index as u8);
        let dark = entry(self.palette.iter().enumerate().min_by_key(|(_, color)| light(color)));
        let bright = entry(self.palette.iter().enumerate().max_by_key(|(_, color)| light(color)));
        for (row, line) in ARROW.iter().enumerate() {
            for (column, pixel) in line.iter().enumerate().filter(|(_, pixel)| **pixel != b'.') {
                let (x, y) = (x as usize + column, y as usize + row);
                if x < WIDTH && y < HEIGHT {
                    self.screen[y * WIDTH + x] = if *pixel == b'X' { dark } else { bright };
                }
            }
        }
    }

    // ---- cartridge side (the ABI) ----------------------------------------

    pub(crate) fn check_mouse(&mut self, function: &str) {
        if self.mouse.refused {
            self.warn(&format!("{function}: the game has no mouse, {CARD} needs the line mouse=yes"));
        }
    }

    /// `part` is 0 for x, 1 for y, 2 and 3 for the movement since the last frame, 4 to know if the game holds the mouse.
    /// x and y are -1 as long as the mouse has not moved.
    pub fn mouse(&mut self, part: i32) -> i32 {
        self.check_mouse("mouse");
        if !(0..=4).contains(&part) {
            self.warn(&format!("mouse: part {part} does not exist, use 0 to 4"));
        }
        let mouse = &self.mouse;
        match part {
            0 => mouse.position.0,
            1 => mouse.position.1,
            2 => mouse.motion.0,
            3 => mouse.motion.1,
            4 => i32::from(mouse.captured),
            _ => 0,
        }
    }

    /// Asks to hold the mouse, or gives it back.
    pub fn capture_mouse(&mut self, on: i32) {
        self.check_mouse("capture_mouse");
        self.mouse.wanted = on != 0;
    }

    /// Replaces the arrow by an image or an animation of a sprite file. `origin` is the one of `sprite_full`: it tells which
    /// point of the image is at the position of the mouse. Returns -1 when the name is unknown.
    pub fn cursor(&mut self, name: &[u8], origin: i32, origin_x: i32, origin_y: i32) -> i32 {
        self.check_mouse("cursor");
        let name = String::from_utf8_lossy(name).into_owned();
        let known = self.library.animated(&name, 0).map(|_| 0).and_then(|answer| {
            if !(0..=10).contains(&origin) {
                Err(format!("cursor: origin {origin} does not exist, use 0 to 10"))
            } else if name.len() > MAX_NAME { Err(format!("cursor: a name has at most {MAX_NAME} bytes")) } else { Ok(answer) }
        });
        if known.is_ok() {
            // The same cursor asked for again goes on with its animation.
            let since = match &self.mouse.cursor {
                Cursor::Picture { name: old, since, .. } if *old == name => *since,
                _ => self.frame,
            };
            self.mouse.cursor = Cursor::Picture { name, since, origin: [origin, origin_x, origin_y] };
        }
        self.answer(known, -1)
    }

    /// 0 hides the cursor, anything else gives the arrow of the console.
    pub fn show_cursor(&mut self, shown: i32) {
        self.check_mouse("cursor");
        self.mouse.cursor = if shown == 0 { Cursor::Hidden } else { Cursor::Arrow };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeMap, sync::Arc};

    fn console(card: &str) -> Console {
        let mut console = Console::new();
        let sheet = "11\n11\n\n22\n22\n";
        let sprites = "palette p 000000 101010 f0f0f0\nsheet aim file=aim.txt size=2x2\nanim aim.turn frames=0,1 speed=30\n";
        let files = [("cart.txt", card), ("sprites.txt", sprites), ("aim.txt", sheet)];
        console.insert_cartridge(Arc::new(files.iter().map(|(n, t)| (n.to_string(), t.as_bytes().to_vec())).collect::<BTreeMap<_, _>>().into_iter().collect()));
        console
    }

    fn frame(console: &mut Console, input: MouseInput) {
        console.insert_mouse(input);
        console.begin_frame(0);
        console.end_frame();
    }

    fn at(x: i32, y: i32) -> MouseInput {
        MouseInput { position: Some((x, y)), motion: (0, 0), available: true }
    }

    fn values(console: &mut Console) -> [i32; 5] {
        [0, 1, 2, 3, 4].map(|part| console.mouse(part))
    }

    #[test]
    fn it_moves_and_stays_on_the_screen() {
        let mut console = console("mouse=yes");
        frame(&mut console, MouseInput::default());
        assert_eq!(values(&mut console), [-1, -1, 0, 0, 0]);
        assert!(console.screen().iter().all(|pixel| *pixel == 0));
        frame(&mut console, at(10, 20));
        assert_eq!(values(&mut console), [10, 20, 0, 0, 0]);
        frame(&mut console, at(i32::MAX, i32::MIN));
        assert_eq!(values(&mut console), [319, 0, 309, -20, 0]);
        frame(&mut console, MouseInput::default());
        assert_eq!(values(&mut console), [319, 0, 0, 0, 0]);
        assert_eq!(console.mouse(-1) + console.mouse(5), 0);
    }

    #[test]
    fn a_game_holds_it_when_the_host_can_give_it() {
        let mut console = console("mouse=yes");
        frame(&mut console, at(10, 20));
        console.capture_mouse(1);
        assert!(console.wants_mouse());
        frame(&mut console, MouseInput { available: false, ..at(11, 20) });
        assert_eq!(values(&mut console), [11, 20, 1, 0, 0]);
        frame(&mut console, MouseInput { motion: (i32::MIN, 3), ..at(50, 50) });
        assert_eq!(values(&mut console), [11, 20, -MAX_MOTION, 3, 1]);
        assert!(console.screen().iter().all(|pixel| *pixel == console.screen()[0]), "no cursor while the game holds the mouse");
        console.capture_mouse(0);
        frame(&mut console, at(12, 20));
        assert_eq!(values(&mut console), [12, 20, 1, 0, 0]);
        assert_eq!(console.take_log(), "");
        frame(&mut console, MouseInput { motion: (1, 1), ..at(12, 20) });
        assert!(console.take_log().contains("`move` does nothing"));
    }

    #[test]
    fn the_cursor_is_an_arrow_or_an_animation() {
        let mut console = console("mouse=yes");
        console.load_sprites(b"sprites.txt");
        console.use_palette(b"p");
        let pixel = |console: &Console, x: usize, y: usize| console.palette[usize::from(console.screen()[y * WIDTH + x])];
        frame(&mut console, at(100, 100));
        assert!(pixel(&console, 100, 100) < 0x202020 && pixel(&console, 101, 102) > 0xe0_0000);
        assert_eq!(console.cursor(b"aim.turn", 5, 0, 0), 0);
        frame(&mut console, at(100, 100));
        assert_eq!((console.screen()[99 * WIDTH + 99], console.screen()[101 * WIDTH + 101]), (1, 0));
        frame(&mut console, at(100, 100));
        assert_eq!(console.cursor(b"aim.turn", 1, 0, 0), 0);
        frame(&mut console, at(100, 100));
        assert_eq!(console.screen()[101 * WIDTH + 101], 2, "asking again does not start the animation again");
        assert_eq!(console.cursor(b"aim.jump", 0, 0, 0), -1);
        assert!(console.last_error.contains("aim.jump"));
        console.unload_sprites(b"sprites.txt");
        console.take_log();
        frame(&mut console, at(100, 100));
        assert!(console.take_log().contains("warning: cursor: "));
        console.show_cursor(0);
        frame(&mut console, at(319, 239));
        assert!(console.screen().iter().all(|pixel| *pixel == 0));
        console.show_cursor(1);
        frame(&mut console, at(319, 239));
        assert_eq!(pixel(&console, 319, 239), pixel(&console, 319, 239).min(0x202020));
    }

    #[test]
    fn a_card_without_mouse_refuses_it_and_says_so() {
        let mut console = console("title=x");
        console.insert_mouse(at(5, 5));
        console.begin_frame(1 << CLICK | 1);
        assert_eq!((values(&mut console), console.button(CLICK as i32), console.button(0)), ([-1, -1, 0, 0, 0], 0, 1));
        console.end_frame();
        assert!(console.screen().iter().all(|pixel| *pixel == 0));
        let log = console.take_log();
        assert!(log.contains("inputs: the game has no mouse") && log.contains("mouse: the game has no mouse, cart.txt needs the line mouse=yes") && log.contains("button: the game has no mouse"), "{log}");
    }

    #[test]
    fn a_state_keeps_it() {
        let mut console = console("mouse=yes");
        console.load_sprites(b"sprites.txt");
        frame(&mut console, at(30, 40));
        console.cursor(b"aim.turn", 10, 1, -1);
        console.capture_mouse(1);
        let files = console.library.files.clone();
        let mut again = Console::from_bytes(&console.to_bytes(), &files).unwrap();
        for console in [&mut console, &mut again] {
            frame(console, MouseInput { available: false, ..at(31, 40) });
        }
        assert_eq!((console.mouse.clone(), console.screen()), (again.mouse.clone(), again.screen()));
        for damaged in [[400, 0, 0, 0], [0, -1, 0, 0], [0, 0, 0, 3i32]] {
            let bytes: Vec<u8> = damaged.iter().chain(&[0; 5]).flat_map(|v: &i32| v.to_le_bytes()).collect();
            assert!(Mouse::read(&mut Reader(&bytes)).is_none(), "{damaged:?}");
        }
    }
}
