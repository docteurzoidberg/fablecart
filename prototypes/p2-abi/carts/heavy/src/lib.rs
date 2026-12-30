//! Does a known amount of work in each frame, often above the limit: both hosts must make the same frames longer, and the music
//! must go on while the picture waits.

use cart_sdk::*;

/// Turns of the loop below for one percent of a load. Measured: it only has to be close.
const PERCENT: u32 = 18_200;

const SONG: &str = "\
sound note wave=square decay=120 sustain=20

song theme tempo=148
note:    C4 E4 G4 E4 C4 E4 G4 B4
";

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    load_sounds(SONG);
    play_music("theme");
}

#[unsafe(no_mangle)]
pub extern "C" fn update() {
    let load = match frame() {
        // One very heavy frame, as when a level loads.
        60 => 550,
        // One heavy frame among light ones: they pay it back, and nothing waits.
        120 => 180,
        // Always too heavy: 40 frames a second. The tests save a state in the middle.
        200..400 => 150,
        _ => 30,
    };
    let mut value = random(1000) as u32 | 1;
    for _ in 0..load * PERCENT {
        value ^= value << 13;
        value ^= value >> 17;
        value = std::hint::black_box(value ^ value << 5);
    }
    clear(0);
    rect(frame() as i32 % 320, 100, 20, 20, 1 + (value & 7) as i32);
}
