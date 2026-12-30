//! `cart.txt`: what the console and its page must know about a game. One `key=value` per line.

use crate::TURNS_PER_SECOND;

pub const CARD: &str = "cart.txt";
pub const MAX_PLAYERS: u32 = 4;
const KEYS: &str = "id, title, author, players, fps, mouse, debug, icon, cover and source";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// Random, given once by the tools: saves of the players belong to it.
    pub id: String,
    pub title: String,
    pub author: String,
    pub players: u32,
    /// Frames per second: 60, or 30 for twice the work in each one.
    pub fps: u32,
    /// The game is played with the mouse, perhaps with other buttons too.
    pub mouse: bool,
    /// The messages of `log` are written. Without it, nothing of them leaves the console.
    pub debug: bool,
    /// An image named as in the game, `SHEET`, `SHEET:NUMBER` or `SHEET.NAME`, or a PNG file.
    pub icon: String,
    /// A PNG file of 320x240, which shows the game on a site.
    pub cover: String,
    /// Whether the published game holds its TypeScript, which anyone can then read.
    pub open_source: bool,
}

pub fn parse(text: &str) -> Result<Card, String> {
    let mut card = Card { players: 1, fps: TURNS_PER_SECOND, ..Default::default() };
    for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let error = |message: String| format!("{CARD}:{}: {message}", index + 1);
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or_else(|| error(format!("expected key=value, got \"{line}\"")))?;
        let value = value.trim();
        match key.trim() {
            "id" if value.len() <= 64 && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') => card.id = value.into(),
            "id" => return Err(error("an id has at most 64 letters, digits and -. Remove the line to get a new one".into())),
            "title" => card.title = value.into(),
            "author" => card.author = value.into(),
            "icon" => card.icon = value.into(),
            "cover" => card.cover = value.into(),
            "source" => match value {
                "open" => card.open_source = true,
                "hidden" => card.open_source = false,
                _ => return Err(error(format!("source must be hidden or open, got \"{value}\""))),
            },
            "mouse" => match value {
                "yes" => card.mouse = true,
                "no" => card.mouse = false,
                _ => return Err(error(format!("mouse must be yes or no, got \"{value}\""))),
            },
            "debug" => match value {
                "yes" => card.debug = true,
                "no" => card.debug = false,
                _ => return Err(error(format!("debug must be yes or no, got \"{value}\""))),
            },
            "fps" => match value {
                "60" => card.fps = TURNS_PER_SECOND,
                "30" => card.fps = TURNS_PER_SECOND / 2,
                _ => return Err(error(format!("fps must be 60 or 30, got \"{value}\""))),
            },
            "players" => {
                let players = value.parse().ok().filter(|p| (1..=MAX_PLAYERS).contains(p));
                card.players = players.ok_or_else(|| error(format!("players must be a number from 1 to {MAX_PLAYERS}, got \"{value}\"")))?;
            }
            other => return Err(error(format!("unknown key \"{other}\": use {KEYS}"))),
        }
    }
    Ok(card)
}

/// The card without what only helps the author.
pub fn without_comments(text: &str) -> String {
    let lines = text.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#'));
    lines.collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_are_read_and_mistakes_name_their_line() {
        let card = parse("# hello\nid=ab-12\ntitle = Zoé = 1\n\nplayers=2\n").unwrap();
        assert_eq!(card, Card { id: "ab-12".into(), title: "Zoé = 1".into(), players: 2, fps: 60, ..Default::default() });
        for (text, expected) in [("title", "cart.txt:1: expected"), ("\nplayers=5", "cart.txt:2: players"), ("id=a b", "an id has"), ("source=no", "source must be hidden or open"), ("fps=50", "fps must be 60 or 30"), ("mouse=1", "mouse must be yes or no"), ("debug=true", "debug must be yes or no"), ("name=x", "unknown key \"name\"")] {
            assert!(parse(text).unwrap_err().contains(expected), "{text}");
        }
    }
}
