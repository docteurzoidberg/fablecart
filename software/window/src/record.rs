//! Keeps what the player does as an input script: an agent can then replay the very same game. Same lines as `web/recorder.js`, read by
//! `core/src/input.rs`.

use crate::inputs::BUTTONS;
use console_core::{Devices, MouseInput, base64};
use std::{fs, path::{Path, PathBuf}};

/// Frames between two writings of the file: a window that is killed loses less than this.
const EVERY: u32 = 300;

pub struct Recorder {
    file: PathBuf,
    /// How the file is called in the command that replays it.
    name: String,
    rules: String,
    reason: String,
    save: String,
    language: String,
    seed: String,
    devices: Devices,
    from: u32,
    held: u64,
    place: Option<(i32, i32)>,
    refused_from: Option<u32>,
    last: u32,
    /// A game where nobody does anything is not worth a file.
    played: bool,
}

/// `right+2:a`
fn names(mask: u64) -> String {
    let all = (0..64).filter(|bit| mask & 1 << bit != 0).filter_map(|bit| {
        let (player, name) = (bit / 16 + 1, BUTTONS.get(bit % 16)?);
        Some(if player == 1 { (*name).to_owned() } else { format!("{player}:{name}") })
    });
    all.collect::<Vec<_>>().join("+")
}

impl Recorder {
    /// The file takes the number after the last one of the folder.
    pub fn new(folder: &Path) -> Self {
        let numbers = fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|f| f.path().file_stem()?.to_str()?.parse::<u32>().ok());
        let file = folder.join(format!("{}.inputs", numbers.max().unwrap_or(0) + 1));
        let name = file.to_string_lossy().into_owned();
        Self { file, name, rules: String::new(), reason: String::new(), save: String::new(), language: String::new(), seed: String::new(), devices: Devices::default(), from: 0, held: 0, place: None, refused_from: None, last: 0, played: false }
    }

    /// The game starts with this save.
    pub fn found(&mut self, save: &[u8]) {
        self.save = format!("save {}\n", base64(save));
    }

    /// The game was given this language, or none.
    pub fn speaks(&mut self, language: &str) {
        self.language = if language.is_empty() { String::new() } else { format!("language {language}\n") };
    }

    /// The random numbers of the game start there.
    pub fn starts(&mut self, seed: u32) {
        self.seed = format!("seed {seed}\n");
    }

    fn rule(&mut self, line: &str) {
        self.rules += line;
        self.rules.push('\n');
        self.played = true;
    }

    /// The game is about to play this frame. `wanted`: it asks to hold the mouse.
    pub fn hold(&mut self, frame: u32, buttons: u64, mouse: MouseInput, wanted: bool, devices: Devices) {
        for (player, device) in (1..).zip(devices).filter(|(player, device)| self.devices[player - 1] != *device) {
            // Not a rule: what the player holds is not a game yet.
            let player = if player == 1 { String::new() } else { format!("{player}:") };
            self.rules += &format!("{frame} device {player}{}\n", device.name());
        }
        self.devices = devices;
        let refused = wanted && !mouse.available;
        if !refused && let Some(line) = self.refusal() {
            self.rule(&line);
        }
        self.refused_from = if refused { self.refused_from.or(Some(frame)) } else { None };
        if wanted && mouse.available {
            if mouse.motion != (0, 0) {
                self.rule(&format!("{frame} move {},{}", mouse.motion.0, mouse.motion.1));
            }
        } else if mouse.position != self.place && let Some((x, y)) = mouse.position {
            self.place = mouse.position;
            self.rule(&format!("{frame} mouse {x},{y}"));
        }
        if buttons != self.held {
            self.last = self.from.max(frame.saturating_sub(1));
            if let Some(line) = self.holding() {
                self.rule(&line);
            }
            (self.from, self.held) = (frame, buttons);
        }
        self.last = frame;
        if frame % EVERY == EVERY - 1 {
            self.write();
        }
    }

    fn holding(&self) -> Option<String> {
        (self.held != 0).then(|| format!("{}-{} {}", self.from, self.last, names(self.held)))
    }

    fn refusal(&self) -> Option<String> {
        self.refused_from.map(|from| format!("{from}-{} uncaptured", self.last))
    }

    fn text(&self) -> String {
        let open: String = [self.holding(), self.refusal()].into_iter().flatten().map(|line| line + "\n").collect();
        format!("# Replay with: fablecart run --inputs {} --frames {}\n{}{}{}{}{}{open}", self.name, self.last + 1, self.reason, self.save, self.language, self.seed, self.rules)
    }

    pub fn stopped(&mut self, why: &str) {
        let line: String = why.lines().next().unwrap_or_default().chars().map(|c| if (' '..='~').contains(&c) { c } else { '?' }).collect();
        self.reason = format!("# The game stopped: {line}\n");
        self.write();
    }

    /// Gives the file, when there is one.
    pub fn write(&self) -> Option<&str> {
        if !self.played && self.held == 0 {
            return None;
        }
        let done = fs::create_dir_all(self.file.parent()?).and_then(|()| fs::write(&self.file, self.text()));
        done.map_err(|e| eprintln!("{}: {e}", self.file.display())).ok()?;
        Some(&self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use console_core::{Device, InputScript};

    #[test]
    fn a_recording_gives_the_same_game() {
        let free = |x, y| MouseInput { position: Some((x, y)), ..Default::default() };
        let held = |dx, dy| MouseInput { position: Some((5, 6)), motion: (dx, dy), available: true };
        let game = [
            (0, MouseInput::default(), false),
            (0b10, free(5, 6), false),
            (0b10, free(5, 6), false),
            (1 << 12 | 1 << 20 | 1 << 48, free(7, 6), false),
            (0, free(7, 6), true),
            (0, free(7, 6), true),
            (1, held(3, -2), true),
            (1, held(0, 0), true),
        ];
        let mut recorder = Recorder::new(Path::new("no-such-folder"));
        recorder.found(b"kept");
        recorder.speaks("pt-BR");
        recorder.starts(4_000_000_000);
        let devices = |frame: usize| [Device::Keyboard, if frame < 4 { Device::Gamepad } else { Device::Xbox }, Device::Gamepad, Device::Gamepad];
        for (frame, (buttons, mouse, wanted)) in game.iter().enumerate() {
            recorder.hold(frame as u32, *buttons, *mouse, *wanted, devices(frame));
        }
        let text = recorder.text();
        assert!(text.starts_with("# Replay with: fablecart run --inputs no-such-folder/1.inputs --frames 8\n"), "{text}");
        let script = InputScript::parse(&text).unwrap();
        assert_eq!((script.save.as_deref(), script.language.as_deref(), script.seed), (Some(&b"kept"[..]), Some("pt-BR"), 4_000_000_000));
        for (frame, (buttons, mouse, wanted)) in game.iter().enumerate() {
            let again = script.mouse(frame as u32);
            assert_eq!(script.buttons(frame as u32), *buttons, "{frame}: {text}");
            assert_eq!(script.devices(frame as u32), devices(frame), "{frame}: {text}");
            assert_eq!(again.motion, if *wanted { mouse.motion } else { (0, 0) }, "{frame}: {text}");
            assert_eq!(again.available, !*wanted || mouse.available, "{frame}: {text}");
            assert!(again.position == mouse.position || mouse.available, "{frame}: {text}");
        }
    }

    #[test]
    fn a_game_where_nobody_plays_has_no_file() {
        let mut recorder = Recorder::new(Path::new("no-such-folder"));
        (0..EVERY * 2).for_each(|frame| recorder.hold(frame, 0, MouseInput::default(), false, [Device::Keyboard; 4]));
        assert_eq!(recorder.write(), None);
    }
}
