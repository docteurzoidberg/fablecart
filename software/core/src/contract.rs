//! The functions of the console, as a cartridge imports them. A cartridge that asks for another one, or for other numbers, is refused before it starts.

use wasmparser::{FuncType, ValType};

/// Module name of the functions of the console.
pub const ABI: &str = "console_v0";

/// Name, then the types: `i` for i32, `f` for f32, `d` for f64, and the result after `:`.
pub const FUNCTIONS: &[(&str, &str)] = &[
    ("animation_image", "iii:i"), ("button", "i:i"), ("button_name", "iii:i"), ("button_pressed", "i:i"), ("capture_mouse", "i"), ("clear", "i"),
    ("color", "ii:i"), ("color_list", "ii:i"), ("cursor", "iiiii:i"), ("draw_pixels", "iiiiii:i"), ("draw_to", "i"), ("fail", "ii"),
    ("floor", "iffffi"), ("font", "ii:i"), ("frame", ":i"), ("image_size", "i:i"), ("language", "ii:i"), ("last_error", "ii:i"), ("library_call", "iii:d"),
    ("library_function", "ii:i"), ("load", "ii:i"), ("load_image", "iiiii:i"), ("load_sample", "iiii:i"), ("load_sounds", "ii:i"), ("load_sprites", "ii:i"), ("load_wav", "iii:i"),
    ("log", "ii"), ("map_cells", "iiiii:i"), ("materials", "ii:i"), ("mix_palettes", "iiiif:i"), ("model", "ii:i"), ("model_size", "i:i"), ("mouse", "i:i"),
    ("plane_bitmap", "i"), ("plane_colors", "ii"), ("plane_off", "i"), ("plane_tiles", "iiii:i"), ("play_music", "iii:i"), ("play_sound", "iifii:i"),
    ("random", ":i"), ("read_image", "iii:i"), ("read_model", "iiii:i"), ("rect", "iiiii"),
    ("resource_read", "iiii:i"), ("resource_size", "ii:i"), ("save", "ii:i"), ("scroll", "iii"), ("scroll_line", "iii"), ("set_color", "ii"), ("set_map", "iii:i"), ("set_tile", "iiiii"), ("sheet_image", "iii:i"), ("show_cursor", "i"),
    ("show_map", "iii:i"), ("sprite_full", "iiiiiffiiii"), ("stop_music", ""), ("stop_sound", "i"), ("text", "iiiii"), ("text_full", "iiiiiiii"),
    ("texture", "ii:i"), ("tile", "iii:i"), ("transform", "iffff"), ("tune_sound", "ifii"), ("unload_sprites", "ii:i"), ("use_palette", "ii:i"),
    ("watch", "iid"),
];

/// Functions of the consoles before 0.3.0. Nothing will ever take these names.
const REMOVED: [&str; 2] = ["sprite", "sprite_ex"];

fn letter(ty: &ValType) -> char {
    match ty {
        ValType::I32 => 'i',
        ValType::F32 => 'f',
        ValType::F64 => 'd',
        _ => '?',
    }
}

/// Whether the console has this function, with these numbers.
pub fn check(name: &str, ty: &FuncType) -> Result<(), String> {
    let Some((_, wanted)) = FUNCTIONS.iter().find(|(known, _)| *known == name) else {
        // A page adds which console made the cartridge.
        let why = if REMOVED.contains(&name) { ": it was removed in Fablecart 0.3.0, build the game again with a newer console" } else { "" };
        return Err(format!("the cartridge needs \"{ABI}.{name}\", which this console does not provide{why}"));
    };
    let mut given: String = ty.params().iter().map(letter).collect();
    if !ty.results().is_empty() {
        given.push(':');
        given.extend(ty.results().iter().map(letter));
    }
    if given == *wanted { Ok(()) } else { Err(format!("the cartridge calls \"{ABI}.{name}\" with other numbers than those of this console")) }
}
