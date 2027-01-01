//! Work done by the console for a game, in points: drawing, sound, images.
//!
//! One point is close to half a nanosecond on the reference machine, a Raspberry Pi CM4. The costs only depend on what the
//! game asks for, never on a time: the count is the same on every machine. The work of the code of the game is
//! counted by `meter.rs`, with the same unit.

use crate::{Console, planes::Shape};

/// Points of a frame for a load of 100 percent: 10 ms on the reference machine at its full speed. A frame has 16.7 ms, but its processor
/// often runs slower to save power, and the picture must be shown too. Above 115 percent, late pictures are usual there.
pub const FULL_LOAD: u64 = 20_000_000;

/// A kind of work, with the name that reports give to it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Clear,
    Rect,
    Text,
    DrawPixels,
    LoadImage,
    ReadImage,
    Sprite,
    TurnedSprite,
    Bitmap,
    Tiles,
    TurnedPlane,
    Voices,
    Other,
}

pub const KINDS: [(Kind, &str); 13] = [
    (Kind::Clear, "clear"),
    (Kind::Rect, "rect"),
    (Kind::Text, "text"),
    (Kind::DrawPixels, "draw_pixels"),
    (Kind::LoadImage, "load_image, load_sprites"),
    (Kind::ReadImage, "read_image"),
    (Kind::Sprite, "sprites, straight"),
    (Kind::TurnedSprite, "sprites, turned or zoomed"),
    (Kind::Bitmap, "bitmap planes"),
    (Kind::Tiles, "tile planes"),
    (Kind::TurnedPlane, "planes with transform or floor"),
    (Kind::Voices, "voices of the sound"),
    (Kind::Other, "other functions"),
];

/// What a frame did, by kind.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Work([u64; KINDS.len()]);

impl Work {
    pub(crate) fn add(&mut self, kind: Kind, points: u64) {
        self.0[kind as usize] += points;
    }

    pub fn total(&self) -> u64 {
        self.0.iter().sum()
    }

    pub fn of(&self, kind: Kind) -> u64 {
        self.0[kind as usize]
    }
}

pub(crate) fn rect(width: usize, height: usize) -> u64 {
    (300 + height * 55 + width * height * 3 / 8) as u64
}

pub(crate) fn pixels_drawn(width: usize, height: usize) -> u64 {
    (300 + height * 120 + width * height * 5 / 2) as u64
}

pub(crate) fn image_loaded(pixels: usize) -> u64 {
    (1000 + pixels * 9) as u64
}

pub(crate) fn image_read(pixels: usize) -> u64 {
    (500 + pixels * 3 / 2) as u64
}

/// A sprite outside of the screen only costs the first part.
pub(crate) const SPRITE: u64 = 1000;

pub(crate) fn straight(pixels: usize) -> u64 {
    pixels as u64 * 10
}

/// `pixels` is the box around the turned image, on the screen.
pub(crate) fn turned(pixels: usize) -> u64 {
    pixels as u64 * 42
}

/// The same for an image that is only zoomed.
pub(crate) fn zoomed(pixels: usize) -> u64 {
    pixels as u64 * 12
}

/// A character, then each square of its picture, larger with the zoom.
pub(crate) const CHARACTER: u64 = 640;

pub(crate) fn dot(zoom: usize) -> u64 {
    (140 + zoom * 25 + zoom * zoom * 3 / 8) as u64
}

pub(crate) const VOICE: u64 = 62_000;
pub(crate) const ECHO: u64 = 45_000;
/// Finding something by its name.
pub(crate) const NAME: u64 = 500;
pub(crate) const PALETTE: u64 = 4_000;
/// Bytes given to the game, or made for it.
pub(crate) fn copied(bytes: usize) -> u64 {
    (1000 + bytes) as u64
}

pub(crate) const SONG: u64 = 3_000;
/// `transform` and `floor` compute every line.
pub(crate) const LINES: u64 = 10_000;
pub(crate) const CELL: u64 = 65;

pub(crate) fn plane(shape: Shape) -> Option<(Kind, u64)> {
    let screen = (crate::PIXELS) as u64;
    match shape {
        Shape::Off => None,
        Shape::Bitmap => Some((Kind::Bitmap, screen * 4)),
        Shape::Tiles { size } => Some((Kind::Tiles, screen * 16 + screen * 8 / size as u64)),
        Shape::Turned { lines } => Some((Kind::TurnedPlane, lines as u64 * crate::WIDTH as u64 * 48)),
    }
}

impl Console {
    pub(crate) fn count(&mut self, kind: Kind, points: u64) {
        self.work.add(kind, points);
    }

    /// Host side: the work since the last call.
    pub fn take_work(&mut self) -> Work {
        std::mem::take(&mut self.work)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HEIGHT;

    #[test]
    fn only_what_is_drawn_costs() {
        let mut console = Console::new();
        console.load_image(1, 16, 16, &[3; 256]);
        console.take_work();
        for (x, pixels) in [(0, 256), (-8, 128), (-16, 0), (i32::MAX, 0)] {
            console.sprite(1, x, 0, 0);
            console.end_frame();
            assert_eq!(console.take_work().of(Kind::Sprite), SPRITE + straight(pixels), "at {x}");
        }
        console.rect(-5, 0, 10, 2, 1);
        console.rect(i32::MAX, 0, i32::MAX, i32::MAX, 1);
        let work = console.take_work();
        assert_eq!(work.of(Kind::Rect), rect(5, 2) + rect(0, HEIGHT));
        assert_eq!(work.total(), work.of(Kind::Rect));
        assert_eq!(console.take_work(), Work::default());
    }

    #[test]
    fn a_picture_that_nobody_sees_costs_the_same() {
        let mut consoles = [Console::new(), Console::new()];
        for frame in 0..3 {
            for (index, console) in consoles.iter_mut().enumerate() {
                console.load_image(1, 16, 16, &[3; 256]);
                console.clear(frame);
                console.sprite(1, 10 * frame, 20, 0);
                console.turned_sprite(1, 100, 20 * frame, 1, 30.0, 2.0);
                if index == 0 { console.end_frame() } else { console.finish_frame() }
            }
            let [first, second] = consoles.each_mut().map(Console::take_work);
            assert_eq!(first, second);
        }
        assert_ne!(consoles[0].frame_hash(), consoles[1].frame_hash());
        consoles[1].draw_picture();
        assert_eq!(consoles[0].frame_hash(), consoles[1].frame_hash());
    }

    #[test]
    fn a_zoom_costs_less_than_an_angle() {
        let mut console = Console::new();
        console.load_image(1, 16, 16, &[3; 256]);
        let mut cost = |angle| {
            console.take_work();
            console.turned_sprite(1, 100, 100, 3, angle, 2.0);
            console.end_frame();
            console.take_work().of(Kind::TurnedSprite) - SPRITE
        };
        // The box has one more line above and two below.
        assert_eq!(cost(0.0), zoomed(35 * 35));
        assert!(cost(0.001) > 3 * cost(0.0));
    }

    #[test]
    fn what_is_read_and_made_ready_is_counted() {
        let mut console = Console::new();
        console.save(&[1; 500]);
        console.take_work();
        console.load();
        console.count_file(2000);
        console.plane_tiles(1, 20, 10, 8);
        console.plane_tiles(1, 0, 10, 8);
        console.plane_bitmap(2);
        console.play_music(b"none", 1);
        assert_eq!(console.take_work().of(Kind::Other), copied(500) + copied(2000) + copied(400) + copied(crate::PIXELS) + SONG);
    }

    #[test]
    fn every_kind_has_its_place() {
        for (place, (kind, _)) in KINDS.iter().enumerate() {
            assert_eq!(*kind as usize, place);
        }
    }
}
