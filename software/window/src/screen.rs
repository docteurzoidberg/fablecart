//! The window, and what the player does with it.

use crate::{inputs, mouse::Mouse, saves, sdl::{Event, Pad, Sdl}};
use console_core::{Device, Devices, HEIGHT, WIDTH, shell::{LOUDEST, Options}};
use std::{error::Error, path::PathBuf, time::{Duration, Instant}};

const ESCAPE: i32 = 41;
const F11: i32 = 68;
/// A menu that nobody touches lets the screen go off. The computer does not count what a gamepad does.
const REST: Duration = Duration::from_secs(5 * 60);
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
    options: Options,
    /// Where the options stay. Without it, they last as long as the window.
    place: Option<PathBuf>,
    /// When the player did something last.
    touched: Instant,
    /// Keys that nobody presses, and when the last one was.
    #[cfg(feature = "trials")]
    typed: (std::time::Instant, std::collections::VecDeque<i32>),
}

impl Screen {
    pub fn open(options: Options, place: Option<PathBuf>) -> Result<Self, Box<dyn Error>> {
        let sdl = Sdl::open("Fablecart", WIDTH, HEIGHT, options.full_screen)?;
        sdl.volume(loudness(options.volume));
        Ok(Self { pads: sdl.pads(Vec::new(), inputs::described), sdl, mouse: Mouse::default(), tapped: 0, old: Some(0), asked: Asked::default(), options, place, touched: Instant::now(), #[cfg(feature = "trials")] typed: (std::time::Instant::now(), Default::default()) })
    }

    pub fn options(&self) -> &Options {
        &self.options
    }

    /// Does what the player has chosen at once, and keeps it.
    pub fn choose(&mut self, options: &Options) {
        if *options == self.options {
            return;
        }
        if options.full_screen != self.options.full_screen {
            self.sdl.fill_screen(options.full_screen);
        }
        self.sdl.volume(loudness(options.volume));
        self.options = options.clone();
        if let Some(place) = &self.place {
            saves::keep(place, self.options.text().as_bytes()).unwrap_or_else(|e| eprintln!("{}: {e}", place.display()));
        }
    }

    /// In a menu: the screen may go off once nobody is there.
    pub fn rest(&self) {
        self.sdl.keep_awake(self.touched.elapsed() < REST);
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
            if !matches!(event, Event::Other) {
                self.touched = Instant::now();
            }
            match event {
                Event::Quit => self.asked.leave = true,
                Event::Key(F11) => self.choose(&Options { full_screen: !self.options.full_screen, ..self.options.clone() }),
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

    /// What each player holds, for the names of the buttons.
    pub fn devices(&self, players: u32) -> Devices {
        let pads: Vec<Device> = self.pads.iter().map(|pad| self.sdl.device(pad)).collect();
        inputs::devices(&pads, players as usize)
    }

    /// Those that the player reads: the one of the options, or those of the computer.
    pub fn languages(&self) -> String {
        if self.options.language.is_empty() { self.sdl.languages() } else { self.options.language.into() }
    }

    /// What the next frame sees, the buttons of the mouse too.
    pub fn take_buttons(&mut self, players: u32) -> u64 {
        let held = self.held(players);
        if held != 0 {
            self.touched = Instant::now();
        }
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

/// Each step sounds like the one before: the ear hears ratios. The last one is the sound as the game makes it, the first one is silence.
fn loudness(volume: u8) -> f32 {
    (f32::from(volume.min(LOUDEST)) / f32::from(LOUDEST)).powi(2)
}
