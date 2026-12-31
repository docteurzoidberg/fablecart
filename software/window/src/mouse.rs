//! The mouse between two frames. Same rules as in the page: see `web/mouse.js`.

use console_core::MouseInput;

/// Bits of the buttons of the mouse, after those of the gamepad of player 1.
const CLICK: u64 = 1 << 12;
const RIGHT_CLICK: u64 = 1 << 13;

#[derive(Default)]
pub struct Mouse {
    /// In pixels of the console. Nothing before its first movement.
    position: Option<(i32, i32)>,
    /// Movements add up until a frame takes them.
    motion: (f32, f32),
    pub buttons: u64,
    /// The window holds it for the game.
    pub held: bool,
}

impl Mouse {
    pub fn moves(&mut self, pixel: (i32, i32), motion: (f32, f32)) {
        if self.held {
            self.motion = (self.motion.0 + motion.0, self.motion.1 + motion.1);
        } else {
            self.position = Some(pixel);
        }
    }

    /// Gives the button that went down, for a click that ends before the next frame.
    pub fn press(&mut self, number: u8, down: bool) -> u64 {
        let button = match number {
            1 => CLICK,
            3 => RIGHT_CLICK,
            _ => return 0,
        };
        self.buttons = if down { self.buttons | button } else { self.buttons & !button };
        if down { button } else { 0 }
    }

    /// What a frame sees. Parts of a pixel wait for the next one. `wanted`: the game asks to hold the mouse.
    pub fn take(&mut self, wanted: bool) -> MouseInput {
        if !wanted {
            self.motion = (0.0, 0.0);
        }
        let whole = (self.motion.0.trunc(), self.motion.1.trunc());
        self.motion = (self.motion.0 - whole.0, self.motion.1 - whole.1);
        MouseInput { position: self.position, motion: (whole.0 as i32, whole.1 as i32), available: self.held }
    }

    /// The game rests: what the mouse did is forgotten.
    pub fn forget(&mut self) {
        (self.motion, self.buttons) = ((0.0, 0.0), 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_mouse_gives_whole_pixels_and_keeps_the_rest() {
        let mut mouse = Mouse { held: true, ..Default::default() };
        mouse.moves((9, 9), (1.75, -0.5));
        assert_eq!(mouse.take(true), MouseInput { position: None, motion: (1, 0), available: true });
        mouse.moves((9, 9), (0.25, -0.5));
        assert_eq!(mouse.take(true).motion, (1, -1));
        mouse.moves((9, 9), (5.0, 5.0));
        assert_eq!((mouse.take(false).motion, mouse.take(true).motion), ((0, 0), (0, 0)));
    }

    #[test]
    fn a_free_mouse_has_a_place_and_buttons() {
        let mut mouse = Mouse::default();
        assert_eq!(mouse.take(false).position, None);
        mouse.moves((3, 4), (1.0, 1.0));
        assert_eq!(mouse.take(false).position, Some((3, 4)));
        assert_eq!((mouse.press(1, true), mouse.press(3, true), mouse.press(2, true), mouse.press(1, false)), (CLICK, RIGHT_CLICK, 0, 0));
        assert_eq!(mouse.buttons, RIGHT_CLICK);
        mouse.forget();
        assert_eq!(mouse.buttons, 0);
    }
}
