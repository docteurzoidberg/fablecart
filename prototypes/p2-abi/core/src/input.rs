//! Scheduled input, shared by both hosts so that they replay the same buttons.
//!
//! One rule per line: `first-last button+button`, or `frame button` for a single frame. `#` starts a comment.
//! `2:left` is the left button of player 2. A line `save BASE64` gives the save that the game finds at the start.

use crate::card::MAX_PLAYERS;

const NAMES: [&str; 12] = ["left", "right", "up", "down", "a", "b", "start", "select", "x", "y", "l", "r"];
/// Room of each player in the mask of all buttons.
pub const PLAYER_BITS: u32 = 16;

fn button_bit(name: &str) -> Option<u64> {
    let (player, name) = match name.split_once(':') {
        Some((player, name)) => (player.parse().ok().filter(|p| (1..=MAX_PLAYERS).contains(p))?, name),
        None => (1, name),
    };
    NAMES.iter().position(|n| *n == name).map(|i| 1 << (i as u32 + (player - 1) * PLAYER_BITS))
}

#[derive(Default)]
pub struct InputScript {
    rules: Vec<(u32, u32, u64)>,
    /// Save of the player when the game started.
    pub save: Option<Vec<u8>>,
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
            let rule = parse_rule(line).ok_or(format!(
                "input line {}: expected `first-last button+button` or `frame button`, with the buttons {} (2:left for player 2), got `{line}`",
                index + 1,
                NAMES.join(", ")
            ))?;
            script.rules.push(rule);
        }
        Ok(script)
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
    let (first, last) = range.split_once('-').unwrap_or((range, range));
    let mask = buttons
        .trim()
        .split('+')
        .try_fold(0, |mask, name| Some(mask | button_bit(name)?))?;
    Some((first.parse().ok()?, last.parse().ok()?, mask))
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
    fn a_recording_holds_the_save() {
        for (text, bytes) in [("", &b""[..]), ("TQ==", b"M"), ("TWE=", b"Ma"), ("TWFu", b"Man"), ("/+8A", b"\xff\xef\0")] {
            assert_eq!(from_base64(text).as_deref(), Some(bytes));
        }
        assert_eq!(InputScript::parse("save TWFu\n3 a").unwrap().save.unwrap(), b"Man");
        assert!(InputScript::parse("save T").is_err() && InputScript::parse("save é").is_err());
    }
}
