//! Draws the menu that opens during a game, over a picture of this game, for the guide: tools/build_images.py runs it.
//!
//!     game_menu TITLE PICTURE OUTPUT        both files are raw RGBA, 320x240
use console_core::{MouseInput, shell::Shell};
use std::{env, error::Error, fs};

/// Frames for the menu to open.
const OPEN: u32 = 30;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [title, picture, output] = &args[..] else { return Err("usage: game_menu TITLE PICTURE OUTPUT".into()) };
    let mut rgba = fs::read(picture)?;
    let mut shell = Shell::pause(title, &rgba, vec![Default::default(); 4], true);
    for _ in 0..OPEN {
        shell.turn(0, MouseInput::default());
    }
    shell.console.draw_picture();
    shell.console.write_rgba(&mut rgba);
    Ok(fs::write(output, rgba)?)
}
