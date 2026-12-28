//! Scheduled input, shared by both hosts so that they replay the same buttons.
//!
//! One rule per line: `first-last button+button`, or `frame button` for a single frame. `#` starts a comment.

const NAMES: [&str; 8] = ["left", "right", "up", "down", "a", "b", "start", "select"];

pub fn button_bit(name: &str) -> Option<u32> {
    NAMES.iter().position(|n| *n == name).map(|i| 1 << i)
}

#[derive(Default)]
pub struct InputScript(Vec<(u32, u32, u32)>);

impl InputScript {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut rules = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let rule = parse_rule(line).ok_or(format!(
                "input line {}: expected `first-last button+button` or `frame button`, with the buttons {}, got `{line}`",
                index + 1,
                NAMES.join(", ")
            ))?;
            rules.push(rule);
        }
        Ok(Self(rules))
    }

    pub fn buttons(&self, frame: u32) -> u32 {
        self.0
            .iter()
            .filter(|(first, last, _)| (*first..=*last).contains(&frame))
            .fold(0, |all, (_, _, mask)| all | mask)
    }
}

fn parse_rule(line: &str) -> Option<(u32, u32, u32)> {
    let (range, buttons) = line.split_once(' ')?;
    let (first, last) = range.split_once('-').unwrap_or((range, range));
    let mask = buttons
        .trim()
        .split('+')
        .try_fold(0, |mask, name| Some(mask | button_bit(name)?))?;
    Some((first.parse().ok()?, last.parse().ok()?, mask))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_combine_and_errors_name_the_line() {
        let script = InputScript::parse("0-5 left # move\n\n3-9 a+up\n20 b").unwrap();
        assert_eq!(script.buttons(4), 0b10101);
        assert_eq!(script.buttons(9), 0b10100);
        assert_eq!([10, 19, 20, 21].map(|f| script.buttons(f)), [0, 0, 0b100000, 0]);
        assert!(InputScript::parse("0-5 left\n6-7 jump").err().unwrap().contains("line 2"));
    }
}
