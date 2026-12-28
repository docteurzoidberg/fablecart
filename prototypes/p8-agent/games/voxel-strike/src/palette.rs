//! All the colors: interface, ground, sky, and the materials of the voxel models.

use cart_sdk::set_color;

// Interface, also used by the images written as text.
pub const BLACK: i32 = 1;
pub const NAVY: i32 = 2;
pub const SLATE: i32 = 3;
pub const WHITE: i32 = 4;
pub const YELLOW: i32 = 5;
pub const ORANGE: i32 = 6;
pub const RED: i32 = 7;
pub const CYAN: i32 = 8;
pub const GREEN: i32 = 9;
pub const GREY: i32 = 10;
pub const DARK_RED: i32 = 11;
const INTERFACE: [i32; 12] =
    [0x000000, 0x0a0a14, 0x16203a, 0x3a4a6a, 0xf8f8f0, 0xffe05a, 0xff9a3c, 0xf04848, 0x6ae8ff, 0x6ee06a, 0xa8b4c8, 0x701828];

/// First entry of the ground: 8 shades for each material.
pub const TERRAIN: i32 = 16;
/// Materials of the ground.
pub mod ground {
    pub const WATER: usize = 0;
    pub const SAND: usize = 1;
    pub const GRASS: usize = 2;
    pub const MEADOW: usize = 3;
    pub const ROCK: usize = 4;
    pub const SNOW: usize = 5;
    pub const TREE: usize = 6;
    pub const DUNE: usize = 7;
    pub const RED_ROCK: usize = 8;
    pub const BASALT: usize = 9;
    pub const ASH: usize = 10;
    pub const LAVA: usize = 11;
    pub const EMBER: usize = 12;
}
const GROUND: [i32; 13] = [
    0x3a78c8, 0xdcc07c, 0x5fa644, 0x7cb84c, 0x90887c, 0xe8eef4, 0x2f7a40, 0xe09a54, 0xb8583a, 0x57505e, 0x746a74, 0xff8a20, 0x8c4a48,
];

pub const SKY: i32 = 128;
pub const SKY_BANDS: i32 = 24;
/// Top, middle and bottom of the sky of each biome.
const SKIES: [[i32; 3]; 3] = [[0x2c62b8, 0x6cb0e8, 0xd4ecf4], [0x6a4a90, 0xd8806c, 0xffd8a0], [0x180c24, 0x5a1c34, 0xc85030]];

/// First entry of the models: 6 shades for each material, from the edges to the brightest face.
pub const MODELS: i32 = 160;
pub const SHADES: i32 = 6;
/// Materials of the models, with the letter used in their drawings.
pub const MATERIALS: [(u8, i32); 11] = [
    (b'w', 0xf0f0f4),
    (b'g', 0x9aa4b4),
    (b'd', 0x4a5064),
    (b'r', 0xe83c3c),
    (b'o', 0xff8c28),
    (b'y', 0xffe048),
    (b'b', 0x3c6cf0),
    (b'c', 0x58e8f8),
    (b'p', 0xb048e0),
    (b'e', 0x48d860),
    // The flash of what is hit: white on every side.
    (b'!', 0xffffff),
];
pub const FLASH: u8 = 10;

pub fn mix(from: i32, to: i32, amount: f32) -> i32 {
    let channel = |shift: i32| {
        let (a, b) = ((from >> shift & 255) as f32, (to >> shift & 255) as f32);
        ((a + (b - a) * amount.clamp(0.0, 1.0)) as i32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

pub fn load() {
    for (index, rgb) in INTERFACE.into_iter().enumerate() {
        set_color(index as i32, rgb);
    }
    for (material, rgb) in GROUND.into_iter().enumerate() {
        for shade in 0..8 {
            set_color(TERRAIN + material as i32 * 8 + shade, mix(0x101020, rgb, 0.36 + shade as f32 * 0.64 / 7.0));
        }
    }
    for (material, (_, rgb)) in MATERIALS.into_iter().enumerate() {
        for shade in 0..SHADES {
            let color = if material == FLASH as usize { 0xffffff } else { mix(0x0c0c1c, rgb, [0.3, 0.45, 0.6, 0.75, 0.88, 1.0][shade as usize]) };
            set_color(MODELS + material as i32 * SHADES + shade, color);
        }
    }
    sky(0, 0, 0.0);
}

/// Sets the sky between those of two biomes. `amount` goes from 0 to 1.
pub fn sky(from: usize, to: usize, amount: f32) {
    let color = |biome: usize, height: f32| {
        let [top, middle, bottom] = SKIES[biome];
        if height < 0.5 { mix(top, middle, height * 2.0) } else { mix(middle, bottom, height * 2.0 - 1.0) }
    };
    for band in 0..SKY_BANDS {
        let height = band as f32 / (SKY_BANDS - 1) as f32;
        set_color(SKY + band, mix(color(from, height), color(to, height), amount));
    }
}

/// Makes the lava glow.
pub fn animate(time: i32) {
    let glow = (time as f32 * 0.07).sin() * 0.5 + 0.5;
    set_color(TERRAIN + ground::LAVA as i32 * 8 + 7, mix(0xf05010, 0xffc040, glow));
}
