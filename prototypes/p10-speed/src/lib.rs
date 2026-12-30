//! Speed of the console: each trial of `trials.txt` does a single kind of work, many times, for 60 frames.

#[path = "../../p6-voxel/game-rust/src/voxel.rs"]
mod voxel;

use cart_sdk::*;
use std::hint::black_box;

const TRIAL_FRAMES: i32 = 60;
const SMALL: i32 = 0;
const MEDIUM: i32 = 1;
const LARGE: i32 = 2;
/// Changed by the trial that loads images.
const SCRATCH: i32 = 3;
const LAND: i32 = 100;

struct Trial {
    name: &'static str,
    times: i32,
}

struct Speed {
    trials: Vec<Trial>,
    bytes: Vec<u8>,
    copy: Vec<u8>,
    /// Each entry gives the place of the next one: the memory cannot guess where the next read goes.
    chain: Vec<u32>,
    sounds: Vec<Sound>,
}

game!(Speed);

impl Game for Speed {
    fn new() -> Self {
        for color in 1..LAND {
            set_color(color, color * 0x020503);
        }
        for (image, side) in [(SMALL, 8), (MEDIUM, 16), (LARGE, 64), (SCRATCH, 64)] {
            // A quarter of the pixels is transparent.
            let pixels: Vec<u8> = (0..side * side).map(|i| if i % 4 == 0 { 0 } else { (i % 90 + 1) as u8 }).collect();
            load_pixels(image, side, side, &pixels);
        }
        load_sounds(include_str!("../sounds.txt"));
        voxel::landscape(7, LAND);
        // A single cycle through every entry (Sattolo).
        let mut chain: Vec<u32> = (0..1 << 18).collect();
        for i in (1..chain.len()).rev() {
            chain.swap(i, random(i as u32) as usize);
        }
        let trials = include_str!("../trials.txt")
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| {
                let (name, times) = line.split_once(' ').expect("a name, then a number");
                Trial { name, times: times.parse().expect("a number") }
            })
            .collect();
        Self { trials, bytes: (0..76800).map(|i| (i % 97) as u8).collect(), copy: vec![0; 76800], chain, sounds: Vec::new() }
    }

    fn update(&mut self) {
        let Some(&Trial { name, times }) = self.trials.get((frame() / TRIAL_FRAMES) as usize) else { return };
        if frame() % TRIAL_FRAMES == 0 {
            self.prepare(name, times);
        }
        self.run(name, times);
    }
}

#[inline(never)]
fn step(x: u32) -> u32 {
    black_box(x).wrapping_add(1)
}

#[inline(never)]
fn other_step(x: u32) -> u32 {
    black_box(x).wrapping_add(3)
}

fn repeat(times: i32, start: u32, mut action: impl FnMut(u32, u32) -> u32) {
    let mut x = black_box(start);
    for i in 0..times as u32 {
        x = action(x, i);
    }
    black_box(x);
}

fn repeat_float(times: i32, mut action: impl FnMut(f32, f32) -> f32) {
    let mut x = black_box(1.5f32);
    let y = black_box(1.000_1f32);
    for _ in 0..times {
        x = action(x, y);
    }
    black_box(x);
}

impl Speed {
    /// Every trial starts with nothing on the screen and no sound.
    fn prepare(&mut self, name: &str, times: i32) {
        for plane in 0..=WINDOW {
            plane_off(plane);
        }
        for sound in self.sounds.drain(..) {
            sound.stop();
        }
        let map: Vec<i16> = (0..64 * 64).map(|i| if i % 5 == 0 { -1 } else { (i % 2) as i16 }).collect();
        match name {
            "clear" | "rect_8x8" | "rect_320x240" | "text_40" | "draw_pixels_320x240" | "plane_bitmap" => plane_bitmap(0),
            "plane_bitmap_4" => (0..times).for_each(|plane| plane_bitmap(plane)),
            "plane_tiles_16" | "plane_turned" | "plane_floor" | "set_tile" | "plane_tiles_8" => {
                let (size, shift) = if name == "plane_tiles_8" { (8, 0) } else { (16, 1) };
                plane_tiles(0, 64, 64, size);
                // The images of a map have the size of its cells.
                set_map(0, &map.iter().map(|&image| if image < 0 { -1 } else { shift }).collect::<Vec<_>>());
            }
            "sound_1" | "sound_16" | "sound_echo_16" => {
                let sound = if name == "sound_echo_16" { "far" } else { "tone" };
                self.sounds = (0..times).map(|i| play_sound(sound, SoundOptions { note: Some(40.0 + i as f32), ..Default::default() })).collect();
            }
            name if name.starts_with("voxel") => {
                plane_bitmap(0);
                voxel::blocks(if name == "voxel_blocks_200" { 8 } else { 0 });
            }
            _ => {}
        }
        if name.starts_with("plane_bitmap") {
            for plane in 0..times {
                draw_to(plane);
                draw_pixels(0, 0, 320, 240, &self.bytes);
            }
        }
    }

    fn run(&mut self, name: &str, times: i32) {
        let turn = (frame() % TRIAL_FRAMES) as f32;
        let place = |i: i32| (i * 37 % 256, i * 53 % 176);
        match name {
            "empty" | "plane_bitmap" | "plane_bitmap_4" | "sound_1" | "sound_16" | "sound_echo_16" => {}
            "integers" => repeat(times, 1, |x, i| (x ^ i).rotate_left(5).wrapping_add(x >> 3)),
            "multiply" => repeat(times, 1, |x, i| x.wrapping_mul(x | 1).wrapping_add(i)),
            "divide" => repeat(times, u32::MAX, |x, i| (x / (i | 1)) ^ 0x7fff_ffff),
            "floats" => repeat_float(times, |x, y| (x + y) * 0.5),
            "float_divide" => repeat_float(times, |x, y| y / x),
            "square_root" => repeat_float(times, |x, y| (x + y).sqrt()),
            "read_in_order" => {
                let bytes = black_box(&self.bytes[..65536]);
                repeat(times, 0, |x, i| x.wrapping_add(u32::from(bytes[(i & 0xffff) as usize])));
            }
            "read_anywhere" => {
                let chain = black_box(&self.chain[..1 << 18]);
                repeat(times, 0, |x, _| chain[(x & 0x3ffff) as usize]);
            }
            "write" => {
                let copy = black_box(&mut self.copy[..65536]);
                repeat(times, 0, |x, i| {
                    copy[(i & 0xffff) as usize] = x as u8;
                    x.wrapping_add(i)
                });
            }
            // Which side is taken cannot be guessed.
            "branches" => repeat(times, 0x1234_5678, |x, _| {
                let next = x ^ (x << 13);
                let next = next ^ (next >> 17);
                let next = next ^ (next << 5);
                if next & 1 == 0 { step(next) } else { next }
            }),
            "calls" => repeat(times, 0, |x, _| step(x)),
            "indirect_calls" => {
                let steps: [fn(u32) -> u32; 2] = black_box([step, other_step]);
                repeat(times, 0, |x, i| steps[(i & 1) as usize](x));
            }
            "copy_64k" => {
                for _ in 0..times {
                    black_box(&mut self.copy[..65536]).copy_from_slice(black_box(&self.bytes[..65536]));
                }
            }
            "button" => repeat(times, 0, |x, _| x + u32::from(button(Button::A))),
            "clear" => (0..times).for_each(|i| clear(i % 90 + 1)),
            "rect_8x8" => (0..times).for_each(|i| rect(place(i).0, place(i).1, 8, 8, i % 90 + 1)),
            "rect_320x240" => (0..times).for_each(|i| rect(0, 0, 320, 240, i % 90 + 1)),
            "text_40" => (0..times).for_each(|i| text("The quick brown fox jumps over 40 dogs!!", 0, i * 8 % 232, 7)),
            "set_tile" => (0..times).for_each(|i| set_tile(0, i % 64, i / 64 % 64, MEDIUM, 0)),
            "draw_pixels_320x240" => (0..times).for_each(|_| draw_pixels(0, 0, 320, 240, &self.bytes)),
            "load_pixels_64x64" => (0..times).for_each(|_| load_pixels(SCRATCH, 64, 64, &self.bytes[..4096])),
            "read_image_64x64" => (0..times).for_each(|_| {
                read_image(LARGE, &mut self.copy[..4096]);
            }),
            "sprite_8x8" => (0..times).for_each(|i| sprite(SMALL, place(i).0, place(i).1, 0)),
            "sprite_16x16" => (0..times).for_each(|i| sprite(MEDIUM, place(i).0, place(i).1, 0)),
            "sprite_64x64" => (0..times).for_each(|i| sprite(LARGE, place(i).0, place(i).1, 0)),
            "sprite_outside" => (0..times).for_each(|i| sprite(MEDIUM, -100, place(i).1, 0)),
            "sprite_turned_16x16" => (0..times).for_each(|i| sprite_ex(MEDIUM, place(i).0, place(i).1, 0, 3, turn * 6.0 + 1.0, 1.0)),
            "sprite_turned_64x64" => (0..times).for_each(|i| sprite_ex(LARGE, place(i).0, place(i).1, 0, 3, turn * 6.0 + 1.0, 1.0)),
            "plane_tiles_8" | "plane_tiles_16" => scroll(0, turn as i32, turn as i32),
            "plane_turned" => transform(0, 512.0, 512.0, turn * 6.0 + 1.0, 1.0),
            "plane_floor" => floor(0, 512.0, 512.0, turn * 6.0, 40.0, 60),
            "voxel_smooth_200" | "voxel_blocks_200" => voxel::draw(128.0, 128.0 - turn, 60.0, turn, 90.0, 200.0),
            "voxel_smooth_400" => voxel::draw(128.0, 128.0 - turn, 60.0, turn, 90.0, 400.0),
            "voxel_cubes" => {
                voxel::look(128.0, 128.0, 40.0, 0.0, 120.0, 200.0);
                for i in 0..times {
                    let (x, y) = place(i);
                    voxel::draw_cube(98.0 + x as f32 / 4.0, 80.0 - y as f32 / 4.0, 20.0 + (i % 40) as f32, 2.0, LAND + i % 7 * 8);
                }
            }
            name => panic!("no trial has the name {name}"),
        }
    }
}
