//! The window, and what the player does with it.

use crate::{inputs, mouse::Mouse, sdl::{Event, Pad, Sdl}};
use console_core::{HEIGHT, WIDTH};
use std::error::Error;

const ESCAPE: i32 = 41;
const F11: i32 = 68;
/// Keys of the system: Alt and Tab, for example, only change the window.
const NOT_FOR_US: [i32; 17] = [43, 57, 70, 71, 83, 127, 128, 129, 224, 226, 227, 228, 230, 231, 102, 101, 118];
/// Control, Alt and the key of the system, on both sides.
const WITH_OTHERS: [usize; 6] = [224, 226, 227, 228, 230, 231];

/// What the player asked since the last look, besides playing.
#[derive(Default, PartialEq)]
pub struct Asked {
    pub leave: bool,
    pub escape: bool,
    /// Another window is in front.
    pub away: bool,
    /// Any key or click, to go on after a pause.
    pub anything: bool,
}

pub struct Screen {
    pub sdl: Sdl,
    pub mouse: Mouse,
    pads: Vec<Pad>,
    /// Buttons that went down since the last frame: a key can go down and up between two of them.
    tapped: u64,
    /// Buttons held since before `forget`: they count again once they are released. Nothing until the next frame looks at them.
    old: Option<u64>,
    pub asked: Asked,
    /// Keys that nobody presses, and when the last one was.
    #[cfg(feature = "trials")]
    typed: (std::time::Instant, std::collections::VecDeque<i32>),
}

impl Screen {
    pub fn open(fullscreen: bool) -> Result<Self, Box<dyn Error>> {
        let sdl = Sdl::open("Fablecart", WIDTH, HEIGHT, fullscreen)?;
        Ok(Self { pads: sdl.pads(Vec::new(), inputs::described), sdl, mouse: Mouse::default(), tapped: 0, old: Some(0), asked: Asked::default(), #[cfg(feature = "trials")] typed: (std::time::Instant::now(), Default::default()) })
    }

    /// Presses these keys, one every 800 ms.
    #[cfg(feature = "trials")]
    pub fn types(&mut self, keys: &[i32]) {
        self.typed = (std::time::Instant::now(), keys.iter().copied().collect());
    }

    /// The next key waits for 800 ms from now.
    #[cfg(feature = "trials")]
    pub fn type_later(&mut self) {
        self.typed.0 = std::time::Instant::now();
    }

    pub fn look(&mut self) {
        #[cfg(feature = "trials")]
        if self.typed.0.elapsed().as_millis() >= 800 {
            // One at a time, even when a slow computer is late: two together would be one press.
            self.typed.0 = std::time::Instant::now();
            if let Some(key) = self.typed.1.pop_front().filter(|key| *key != 0) {
                self.key(key);
            }
        }
        while let Some(event) = self.sdl.event() {
            match event {
                Event::Quit => self.asked.leave = true,
                Event::Key(F11) => self.sdl.toggle_fullscreen(),
                Event::Key(key) => self.key(key),
                Event::FocusLost => self.asked.away = true,
                Event::PadsChanged => self.pads = self.sdl.pads(std::mem::take(&mut self.pads), inputs::described),
                Event::Mouse { x, y, dx, dy } => self.mouse.moves(self.sdl.pixel(x, y), (dx, dy)),
                Event::Button { number, down } => {
                    self.tapped |= self.mouse.press(number, down);
                    self.asked.anything |= down;
                }
                Event::Other => {}
            }
        }
    }

    fn key(&mut self, key: i32) {
        if NOT_FOR_US.contains(&key) || WITH_OTHERS.iter().any(|other| self.sdl.held(*other)) {
            return;
        }
        self.asked.escape |= key == ESCAPE;
        self.asked.anything = true;
        self.tapped |= inputs::key(key);
    }

    /// Buttons of the gamepads and of the keyboard, held now.
    pub fn held(&self, players: u32) -> u64 {
        inputs::held(&self.sdl, &self.pads, players as usize)
    }

    /// What the next frame sees, the buttons of the mouse too.
    pub fn take_buttons(&mut self, players: u32) -> u64 {
        let held = self.held(players);
        let old = self.old.map_or(held, |old| old & held);
        self.old = Some(old);
        held & !old | self.mouse.buttons | std::mem::take(&mut self.tapped)
    }

    /// Nothing that came before counts any more.
    pub fn forget(&mut self) {
        self.asked = Asked::default();
        self.tapped = 0;
        self.old = None;
        self.mouse.forget();
    }

    /// Holds the mouse for the game, or gives it back.
    pub fn hold_mouse(&mut self, on: bool) {
        if self.mouse.held != on {
            self.mouse.held = self.sdl.hold_mouse(on);
        }
    }
}
