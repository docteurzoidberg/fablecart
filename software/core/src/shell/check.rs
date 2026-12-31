//! CHECK, the start of the console: the processor, the picture, the sound and the cartridge answer one by one, each with a note, then together.

use super::style::{self, LIGHTS, MIST, NAME, WHITE, write};
use crate::{Console, WIDTH};

/// Frames of the whole animation.
pub const LENGTH: u32 = 150;
const FIRST: i32 = 12;
const EVERY: i32 = 10;
/// Everything has answered.
const READY: i32 = FIRST + 4 * EVERY + 8;
/// What answers, and its note: D5, A5, G5, D6.
const LINES: [(&str, f32); 4] = [("PROCESSOR", 74.0), ("PICTURE", 81.0), ("SOUND", 79.0), ("CARTRIDGE", 86.0)];
/// D5, F#5, A5 and D6 together, over D3 and A3.
const CHORD: [f32; 4] = [74.0, 78.0, 81.0, 86.0];
const MEMORY: i32 = 16_384;

/// The letters of the name, 7 by 8 blocks, one byte for each line.
const LETTERS: [[u8; 8]; 9] = [
    [0x7f, 0x7f, 0x60, 0x7c, 0x7c, 0x60, 0x60, 0x60],
    [0x3e, 0x7f, 0x63, 0x63, 0x7f, 0x7f, 0x63, 0x63],
    [0x7e, 0x7f, 0x63, 0x7e, 0x7e, 0x63, 0x7f, 0x7e],
    [0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x7f, 0x7f],
    [0x7f, 0x7f, 0x60, 0x7c, 0x7c, 0x60, 0x7f, 0x7f],
    [0x3f, 0x7f, 0x60, 0x60, 0x60, 0x60, 0x7f, 0x3f],
    [0x3e, 0x7f, 0x63, 0x63, 0x7f, 0x7f, 0x63, 0x63],
    [0x7e, 0x7f, 0x63, 0x63, 0x7e, 0x6c, 0x66, 0x63],
    [0x7f, 0x7f, 0x1c, 0x1c, 0x1c, 0x1c, 0x1c, 0x1c],
];
const BLOCK: i32 = 3;
const STEP: i32 = 23;
const HIGH: i32 = 8 * BLOCK;
const TOP: i32 = 92;

/// The lines of the name above `shown`, from its top.
fn name(console: &mut Console, shown: i32) {
    let left = (WIDTH as i32 - (LETTERS.len() as i32 * STEP - 2)) / 2;
    for (index, rows) in (0..).zip(&LETTERS) {
        let full = |x: i32, y: i32| x >= 0 && y >= 0 && x < 7 * BLOCK && y < HIGH && rows[(y / BLOCK) as usize] & 0x40 >> (x / BLOCK) != 0;
        for y in 0..shown.min(HIGH + 2) {
            for x in 0..7 * BLOCK + 2 {
                let color = if full(x, y) {
                    if full(x, y - 1) && full(x - 1, y) { NAME + y / BLOCK } else { NAME + 8 }
                } else if full(x - 2, y - 2) || full(x - 1, y - 1) {
                    NAME + 9
                } else {
                    continue;
                };
                console.rect(left + index * STEP + x, TOP + y, 1, 1, color);
            }
        }
    }
}

/// One frame of the start, with its sounds. `t` counts from 0.
pub fn draw(console: &mut Console, t: u32, version: &str) {
    let t = t as i32;
    style::empty(console);
    for (index, (_, note)) in (0..).zip(LINES) {
        if t == FIRST + index * EVERY {
            console.play_sound(b"check", note, 100, 0);
        }
    }
    if t == READY {
        for note in CHORD {
            console.play_sound(b"ready", note, 100, 0);
        }
        console.play_sound(b"floor", 50.0, 100, 0);
        console.play_sound(b"floor", 57.0, 60, 0);
    }
    if t < READY {
        write(console, &format!("FABLECART BIOS {version}"), 16, 16, WHITE, 2);
        write(console, &format!("MEMORY {:05} KB", (t * MEMORY / (READY - 8)).min(MEMORY)), 16, 40, MIST, 2);
        for (index, ((label, _), light)) in (0..).zip(LINES.into_iter().zip(LIGHTS)) {
            let since = t - FIRST - index * EVERY;
            if since < 0 {
                continue;
            }
            let (y, color) = (72 + index * 22, if since < 3 { WHITE } else { light });
            write(console, label, 40, y, WHITE, 2);
            let mut x = 40 + label.len() as i32 * 8 + 6;
            while x < 236 {
                console.rect(x, y + 8, 2, 2, MIST);
                x += 8;
            }
            write(console, "OK", 244, y, color, 2);
            console.rect(16, y - 2, 14, 14, color);
        }
        if t / 6 % 2 == 0 {
            console.rect(16, 160, 8, 10, WHITE);
        }
        return;
    }
    // The four lights leave their lines and become a bar under the name, which a line of light uncovers.
    let since = t - READY;
    let left = 14 - since.min(14);
    // From 0 to 2744, fast then slow.
    let eased = 14 * 14 * 14 - left * left * left;
    let between = |from: i32, to: i32| from + ((to - from) * eased + 1372).div_euclid(2744);
    for (index, light) in (0..).zip(LIGHTS) {
        console.rect(between(16, 56 + index * 53), between(70 + index * 22, TOP + HIGH + 14), between(14, 49), between(14, 6), light);
    }
    let shown = since * 3;
    name(console, shown);
    if shown < HIGH + 2 {
        console.rect(40, TOP + shown, 240, 2, WHITE);
    }
    if since > 24 {
        style::write_middle(console, "16384 KB OK", WIDTH as i32 / 2, TOP + HIGH + 34, MIST, 1);
    }
}
