//! Scheduled input, shared by both hosts so that they replay the same buttons.
//!
//! One rule per line: `first-last button+button`, or `frame button` for a single frame. `#` starts a comment.
//! `2:left` is the left button of player 2. A line `save BASE64` gives the save that the game finds at the start.
//!
//! The mouse: `20 mouse 120,80` places it, and it stays there. `40-80 mouse 120,80 to 200,90` moves it in a straight line.
//! For a game that holds it, `40-80 move 3,-1` is its movement on each frame, and `90-120 uncaptured` the frames where the
//! game asks for it without getting it, as when the player pressed Escape.
//!
//! `language en` is the language of the player. `0 device keyboard`, `300 device 2:xbox`: what a player holds from this frame on, for the names of the
//! buttons. Without these lines, the first language of the game, and the names of the console.
//!
//! `seed 12345` is where the random numbers start, from 0 to 4294967295. Without it, 0.

use crate::{Device, Devices, HEIGHT, MouseInput, WIDTH, card::MAX_PLAYERS, mouse::CLICK};

const NAMES: [&str; 14] = ["left", "right", "up", "down", "a", "b", "start", "select", "x", "y", "l", "r", "click", "rightclick"];
/// Room of each player in the mask of all buttons.
pub const PLAYER_BITS: u32 = 16;

fn button_bit(name: &str) -> Option<u64> {
    let (player, name) = match name.split_once(':') {
        Some((player, name)) => (player.parse().ok().filter(|p| (1..=MAX_PLAYERS).contains(p))?, name),
        None => (1, name),
    };
    let button = NAMES.iter().position(|n| *n == name)? as u32;
    // There is only one mouse.
    (button < CLICK || player == 1).then(|| 1 << (button + (player - 1) * PLAYER_BITS))
}

type Point = (i32, i32);
/// First and last frames, then two values.
type Span = (u32, u32, Point, Point);

#[derive(Default)]
pub struct InputScript {
    rules: Vec<(u32, u32, u64)>,
    /// Where the mouse goes, where it is given its movement, and where a game cannot hold it. In the order of the frames.
    places: Vec<Span>,
    moves: Vec<Span>,
    uncaptured: Vec<Span>,
    /// From which frame, and which player.
    devices: Vec<(u32, usize, Device)>,
    /// Save of the player when the game started.
    pub save: Option<Vec<u8>>,
    /// Those that the player reads, the preferred one first.
    pub language: Option<String>,
    /// Where the random numbers start.
    pub seed: u32,
}

impl InputScript {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut script = Self::default();
        for (index, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if let Some(save) = line.strip_prefix("save ") {
                script.save = Some(from_base64(save.trim()).ok_or(format!("input line {}: this save is damaged", index + 1))?);
                continue;
            }
            if let Some(language) = line.strip_prefix("language ") {
                script.language = Some(language.trim().into());
                continue;
            }
            if let Some(seed) = line.strip_prefix("seed ") {
                script.seed = seed.trim().parse().map_err(|_| format!("input line {}: expected `seed NUMBER`, from 0 to {}, got `{line}`", index + 1, u32::MAX))?;
                continue;
            }
            if let Some(done) = script.parse_device(line).or_else(|| script.parse_mouse(line)) {
                done.map_err(|expected| format!("input line {}: expected {expected}, got `{line}`", index + 1))?;
                continue;
            }
            let rule = parse_rule(line).ok_or(format!(
                "input line {}: expected `first-last button+button` or `frame button`, with the buttons {} (2:left for player 2), or `frame mouse x,y`, got `{line}`",
                index + 1,
                NAMES.join(", ")
            ))?;
            script.rules.push(rule);
        }
        for spans in [&mut script.places, &mut script.moves, &mut script.uncaptured] {
            // For the same frame, the last line wins.
            spans.sort_by_key(|span| span.0);
        }
        script.devices.sort_by_key(|device| device.0);
        Ok(script)
    }

    /// Nothing when the line is not about a device, or what it should have been.
    fn parse_device(&mut self, line: &str) -> Option<Result<(), String>> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [frame, "device", rest @ ..] = &words[..] else { return None };
        let device = |text: &str| {
            let (player, name) = text.split_once(':').unwrap_or(("1", text));
            let player = player.parse().ok().filter(|player| (1..=MAX_PLAYERS as usize).contains(player))?;
            Some((frame.parse().ok()?, player - 1, Device::find(name)?))
        };
        let found = if let [text] = rest { device(text) } else { None };
        Some(found.map(|device| self.devices.push(device)).ok_or_else(|| format!("`frame device NAME` or `frame device 2:NAME`, with {}", Device::names())))
    }

    /// What each player holds on a frame.
    pub fn devices(&self, frame: u32) -> Devices {
        let mut devices = Devices::default();
        for (_, player, device) in self.devices.iter().take_while(|(from, ..)| *from <= frame) {
            devices[*player] = *device;
        }
        devices
    }

    /// Nothing when the line is not about the mouse, or what it should have been.
    fn parse_mouse(&mut self, line: &str) -> Option<Result<(), String>> {
        let mut words = line.split_whitespace();
        let (frames, kind) = (words.next()?, words.next()?);
        let rest: Vec<&str> = words.collect();
        let point = |text: &str| text.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
        let inside = |text: &str| point(text).filter(|(x, y)| (0..WIDTH as i32).contains(x) && (0..HEIGHT as i32).contains(y));
        let ((spans, values), expected) = match kind {
            "mouse" => {
                let values = match rest[..] {
                    [at] => inside(at).map(|p| (p, p)),
                    [from, "to", to] => inside(from).zip(inside(to)),
                    _ => None,
                };
                let expected = format!("`frame mouse x,y` or `first-last mouse x,y to x,y`, from 0,0 to {},{}", WIDTH - 1, HEIGHT - 1);
                ((&mut self.places, values), expected)
            }
            "move" => {
                let values = if let [by] = rest[..] { point(by).map(|p| (p, p)) } else { None };
                ((&mut self.moves, values), "`first-last move x,y`, for a game that holds the mouse".into())
            }
            "uncaptured" => ((&mut self.uncaptured, rest.is_empty().then_some(((0, 0), (0, 0)))), "`first-last uncaptured`".into()),
            _ => return None,
        };
        let span = parse_frames(frames).zip(values).map(|((first, last), (from, to))| (first, last, from, to));
        Some(span.map(|span| spans.push(span)).ok_or(expected))
    }

    /// The mouse on a frame.
    pub fn mouse(&self, frame: u32) -> MouseInput {
        // Recorded games have a line for almost every frame: the last one that began is searched, not read one by one.
        let latest = |spans: &[Span]| spans.partition_point(|span| span.0 <= frame).checked_sub(1).map(|index| spans[index]);
        let current = |spans: &[Span]| latest(spans).filter(|span| frame <= span.1);
        let position = latest(&self.places).map(|(first, last, from, to)| {
            let (done, all) = (i64::from(frame.min(last) - first), i64::from((last - first).max(1)));
            let between = |from: i32, to: i32| if first == last { to } else { from + (i64::from(to - from) * done / all) as i32 };
            (between(from.0, to.0), between(from.1, to.1))
        });
        MouseInput { position, motion: current(&self.moves).map_or((0, 0), |span| span.2), available: current(&self.uncaptured).is_none() }
    }

    /// Buttons of all the players, 16 bits each.
    pub fn buttons(&self, frame: u32) -> u64 {
        self.rules
            .iter()
            .filter(|(first, last, _)| (*first..=*last).contains(&frame))
            .fold(0, |all, (_, _, mask)| all | mask)
    }
}

fn parse_rule(line: &str) -> Option<(u32, u32, u64)> {
    let (range, buttons) = line.split_once(' ')?;
    let (first, last) = parse_frames(range)?;
    let mask = buttons
        .trim()
        .split('+')
        .try_fold(0, |mask, name| Some(mask | button_bit(name)?))?;
    Some((first, last, mask))
}

/// `40-80`, or `40` for a single frame.
fn parse_frames(text: &str) -> Option<(u32, u32)> {
    let (first, last) = text.split_once('-').unwrap_or((text, text));
    let (first, last) = (first.parse().ok()?, last.parse().ok()?);
    (first <= last).then_some((first, last))
}

/// For the save of a recorded game.
pub fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let group = |part: &[u8]| {
        let bits = part.iter().fold(0, |bits, byte| bits << 8 | u32::from(*byte)) << (8 * (3 - part.len()));
        (0..4).map(|i| if i <= part.len() { DIGITS[(bits >> (18 - 6 * i) & 63) as usize] as char } else { '=' }).collect::<String>()
    };
    bytes.chunks(3).map(group).collect()
}

fn from_base64(text: &str) -> Option<Vec<u8>> {
    let digits = text.trim_end_matches('=').bytes().map(|b| {
        Some(u32::from(match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        }))
    });
    let digits: Vec<u32> = digits.collect::<Option<_>>()?;
    let bytes = digits.chunks(4).flat_map(|group| {
        let value = group.iter().fold(0, |all, d| all << 6 | d) << (6 * (4 - group.len()));
        value.to_be_bytes()[1..group.len()].to_vec()
    });
    (digits.len() % 4 != 1).then(|| bytes.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_combine_and_errors_name_the_line() {
        let script = InputScript::parse("0-5 left # move\n\n3-9 a+up\n20 b\n30 2:left+4:r+x").unwrap();
        assert_eq!(script.buttons(4), 0b10101);
        assert_eq!(script.buttons(9), 0b10100);
        assert_eq!([10, 19, 20, 21].map(|f| script.buttons(f)), [0, 0, 0b100000, 0]);
        assert_eq!(script.buttons(30), 1 << 16 | 1 << 59 | 1 << 8);
        assert!(InputScript::parse("0-5 left\n6-7 jump").err().unwrap().contains("line 2"));
        assert!(InputScript::parse("0 5:a").is_err() && InputScript::parse("0 0:a").is_err());
    }

    #[test]
    fn the_mouse_goes_from_place_to_place() {
        let script = InputScript::parse("50 mouse 9,9\n10 mouse 100,50\n20-30 mouse 100,50 to 0,239\n20-22 click+a\n30-32 move -3,4\n60-70 uncaptured").unwrap();
        let places = [9, 10, 19, 20, 25, 30, 49, 50].map(|frame| script.mouse(frame).position);
        assert_eq!(places, [None, Some((100, 50)), Some((100, 50)), Some((100, 50)), Some((50, 144)), Some((0, 239)), Some((0, 239)), Some((9, 9))]);
        assert_eq!([29, 30, 32, 33].map(|frame| script.mouse(frame).motion), [(0, 0), (-3, 4), (-3, 4), (0, 0)]);
        assert_eq!([59, 60, 70, 71].map(|frame| script.mouse(frame).available), [true, false, false, true]);
        assert_eq!(script.buttons(21), 1 << 12 | 1 << 4);
        for (line, expected) in [("5 mouse 320,0", "from 0,0 to 319,239"), ("5 mouse", "frame mouse"), ("9-5 mouse 1,1", "frame mouse"), ("5 move 1", "move x,y"), ("5 uncaptured 3", "uncaptured"), ("5 2:click", "buttons"), ("5 mouse 1,1 2,2", "to x,y")] {
            let error = InputScript::parse(line).err().unwrap();
            assert!(error.contains(expected) && error.contains(line), "{error}");
        }
    }

    #[test]
    fn a_recording_says_what_the_players_hold_and_read() {
        use Device::{Gamepad, Keyboard, Nintendo, Xbox};
        let script = InputScript::parse("language en-GB,fr\n300 device xbox\n0 device keyboard\n20 device 2:nintendo\n5 a").unwrap();
        assert_eq!(script.language.as_deref(), Some("en-GB,fr"));
        assert_eq!([0, 20, 300].map(|frame| script.devices(frame)), [[Keyboard, Gamepad, Gamepad, Gamepad], [Keyboard, Nintendo, Gamepad, Gamepad], [Xbox, Nintendo, Gamepad, Gamepad]]);
        assert_eq!(InputScript::default().devices(7), Devices::default());
        for line in ["5 device", "5 device phone", "5 device 5:xbox", "5 device 0:xbox", "x device xbox", "5 device xbox xbox"] {
            let error = InputScript::parse(line).err().unwrap();
            assert!(error.contains("playstation") && error.contains(line), "{error}");
        }
    }

    #[test]
    fn a_recording_holds_the_save() {
        for (text, bytes) in [("", &b""[..]), ("TQ==", b"M"), ("TWE=", b"Ma"), ("TWFu", b"Man"), ("/+8A", b"\xff\xef\0")] {
            assert_eq!(from_base64(text).as_deref(), Some(bytes));
            assert_eq!(base64(bytes), text);
        }
        assert_eq!((InputScript::parse("seed 4294967295").unwrap().seed, InputScript::default().seed), (u32::MAX, 0));
        for line in ["seed x", "seed -1", "seed 4294967296"] {
            assert!(InputScript::parse(line).err().unwrap().contains("line 1: expected `seed NUMBER`"));
        }
        assert_eq!(InputScript::parse("save TWFu\n3 a").unwrap().save.unwrap(), b"Man");
        assert!(InputScript::parse("save T").is_err() && InputScript::parse("save é").is_err());
    }
}
