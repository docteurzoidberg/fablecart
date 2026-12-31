//! The keyboard and the gamepads, as the buttons of the console. Same places as in the page: see `web/gamepads.js`.

use crate::sdl::{Pad, Sdl};
use console_core::{Device, Devices};
use std::ffi::c_int;

/// The last two are those of the mouse.
pub const BUTTONS: [&str; 14] = ["left", "right", "up", "down", "a", "b", "start", "select", "x", "y", "l", "r", "click", "rightclick"];
/// Places of the keys, whatever the language of the keyboard: arrows, X, C, Enter, right Shift, S, D, E, R.
const KEYS: [(usize, u32); 12] = [(80, 0), (79, 1), (82, 2), (81, 3), (27, 4), (6, 5), (40, 6), (229, 7), (22, 8), (7, 9), (8, 10), (21, 11)];
/// Buttons of a usual gamepad: B down, A right, Y left, X up.
const PAD: [(c_int, u32); 12] = [(13, 0), (14, 1), (11, 2), (12, 3), (1, 4), (0, 5), (6, 6), (4, 7), (3, 8), (2, 9), (9, 10), (10, 11)];
const TILT: i16 = 16_000;
const DESCRIBED: &str = include_str!("../pads.txt");

/// The button of a key, or nothing.
pub fn key(place: i32) -> u64 {
    KEYS.iter().find(|(key, _)| *key as i32 == place).map_or(0, |(_, bit)| 1 << bit)
}

/// The buttons of a gamepad described in `pads.txt`.
pub fn described(vendor: u16, product: u16) -> Option<Vec<(c_int, u32)>> {
    find(DESCRIBED, &format!("{vendor:04x}:{product:04x}"))
}

fn find(text: &str, id: &str) -> Option<Vec<(c_int, u32)>> {
    let line = text.lines().find_map(|line| line.strip_prefix(id))?;
    line.split_whitespace().map(|part| {
        let (name, number) = part.split_once('=')?;
        Some((number.parse().ok()?, BUTTONS.iter().position(|b| *b == name)? as u32))
    }).collect()
}

fn pad_buttons(sdl: &Sdl, pad: &Pad) -> u64 {
    match pad {
        Pad::Described { joystick, buttons } => buttons.iter().filter(|(number, _)| sdl.joystick_button(*joystick, *number)).fold(0, |mask, (_, bit)| mask | 1 << bit),
        Pad::Known(pad) => {
            let held = PAD.iter().filter(|(number, _)| sdl.pad_button(*pad, *number)).fold(0, |mask, (_, bit)| mask | 1 << bit);
            let (x, y) = (sdl.pad_axis(*pad, 0), sdl.pad_axis(*pad, 1));
            held | u64::from(x < -TILT) | u64::from(x > TILT) << 1 | u64::from(y < -TILT) << 2 | u64::from(y > TILT) << 3
                | u64::from(sdl.pad_axis(*pad, 4) > TILT) << 10 | u64::from(sdl.pad_axis(*pad, 5) > TILT) << 11
        }
    }
}

/// The player of a gamepad, from 0. Without enough of them for everybody, the keyboard is a player too.
fn player(index: usize, pads: usize, players: usize) -> usize {
    if players == 1 { 0 } else { index + usize::from(pads < players) }
}

/// What each player holds: a gamepad comes before the keyboard, and the first one before the others.
pub fn devices(pads: &[Device], players: usize) -> Devices {
    let mut devices = Devices::default();
    devices[0] = Device::Keyboard;
    for (index, pad) in pads.iter().enumerate().rev() {
        if let Some(device) = devices[..players.min(4)].get_mut(player(index, pads.len(), players)) {
            *device = *pad;
        }
    }
    devices
}

/// Buttons of all the players, 16 bits each. Alone, the player has the keyboard and every gamepad.
pub fn held(sdl: &Sdl, pads: &[Pad], players: usize) -> u64 {
    let keyboard = KEYS.iter().filter(|(key, _)| sdl.held(*key)).fold(0, |mask, (_, bit)| mask | 1 << bit);
    pads.iter().enumerate().fold(keyboard, |mask, (index, pad)| {
        let player = player(index, pads.len(), players);
        if player < players { mask | pad_buttons(sdl, pad) << (16 * player) } else { mask }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_player_has_the_names_of_their_gamepad() {
        use Device::{Gamepad, Keyboard, Nintendo, Xbox};
        assert_eq!(devices(&[], 2), [Keyboard, Gamepad, Gamepad, Gamepad]);
        assert_eq!(devices(&[Xbox, Nintendo], 1)[0], Xbox);
        assert_eq!(devices(&[Xbox], 2)[..2], [Keyboard, Xbox]);
        assert_eq!(devices(&[Xbox, Nintendo, Xbox], 2)[..2], [Xbox, Nintendo]);
    }

    #[test]
    fn unknown_gamepads_come_from_the_file() {
        assert_eq!(described(0x1eaf, 0x0024), Some(vec![(0, 8), (1, 4), (2, 5), (3, 9), (8, 7), (9, 6)]));
        assert_eq!(described(1, 2), None);
        assert_eq!(find("0001:0002 a=x", "0001:0002"), None);
    }
}
