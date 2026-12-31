//! `cart.txt`, the card of a game: written once, then completed when its `id` is missing.

use console_core::card::{Card, parse};
use std::{collections::hash_map::RandomState, fs, hash::{BuildHasher, Hasher}, path::Path};

pub const FILE: &str = "game/cart.txt";

/// Saves of the players belong to this number: it only has to be different for every game.
fn random_id() -> String {
    const LETTERS: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
    // Each state is made from numbers that the system draws at random.
    let mut bits = (0..2).fold(0u128, |all, _| all << 64 | u128::from(RandomState::new().build_hasher().finish()));
    let mut id = String::new();
    for _ in 0..16 {
        id.push(char::from(LETTERS[(bits % 32) as usize]));
        bits /= 32;
    }
    id
}

fn id_line() -> String {
    format!("# Saves of the players belong to this id: never change it, but remove it from a copy that becomes another game.\nid={}\n", random_id())
}

/// `tiny-garden` becomes "Tiny Garden".
fn title(folder: &str) -> String {
    let words = folder.split(['-', '_', ' ']).filter(|w| !w.is_empty());
    let capital = |word: &str| word.chars().take(1).flat_map(char::to_uppercase).chain(word.chars().skip(1)).collect::<String>();
    words.map(capital).collect::<Vec<_>>().join(" ")
}

/// `Tiny Garden!` becomes "tiny-garden", for the file to publish.
pub fn file_name(title: &str) -> String {
    let words = title.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    let name = words.collect::<Vec<_>>().join("-").to_lowercase();
    if name.is_empty() { "game".into() } else { name }
}

pub fn new(folder: &str) -> String {
    let rest = "author=\n# For sites and menus, what the player does in one short sentence. One line for each language, the one of the player first:\n# description.fr=... then description.en=... and others\n# Languages of the texts of the game, the one of the player first. The game reads the right one with language().\n# languages=fr,en\n# 1 to 4.\nplayers=1\n# Frames per second: 60, or 30 for twice the work in each one.\nfps=60\n# yes when the game reads the mouse.\nmouse=no\n\
        # yes while you look for a mistake: log() writes nothing without it. Back to no before publishing.\ndebug=no\n\
        # An image of sprites.txt, such as hero:4 or hero.jump, or a PNG file.\nicon=\n\
        # A PNG file of 320x240 for the page of the game, such as cover.png.\ncover=\n\
        # hidden, or open to let anyone read the TypeScript of the published game.\nsource=hidden\n";
    format!("{}title={}\n{rest}", id_line(), title(folder))
}

pub fn read() -> Result<Card, String> {
    let text = fs::read_to_string(FILE).map_err(|e| format!("{FILE}: {e}"))?;
    // Messages of the console only know the folder of the game.
    parse(&text).map_err(|e| format!("game/{e}"))
}

/// Adds what the card must have. Returns what was done, to tell it.
pub fn complete() -> Result<Option<String>, String> {
    let write = |text: String| fs::write(FILE, text).map_err(|e| format!("{FILE}: {e}"));
    if !Path::new(FILE).exists() {
        let folder = std::env::current_dir().ok().and_then(|f| Some(f.file_name()?.to_string_lossy().into_owned()));
        write(new(&folder.unwrap_or_default()))?;
        return Ok(Some(format!("{FILE} was missing: it was created, check its title and its players")));
    }
    let text = fs::read_to_string(FILE).map_err(|e| format!("{FILE}: {e}"))?;
    if !read()?.id.is_empty() {
        return Ok(None);
    }
    let rest: Vec<&str> = text.lines().filter(|l| l.split('=').next().is_none_or(|key| key.trim() != "id")).collect();
    write(id_line() + &rest.join("\n") + "\n")?;
    Ok(Some(format!("{FILE} had no id: one was added, keep it in the next versions of the game")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_card_is_valid_and_unique() {
        let (first, second) = (parse(&new("tiny-garden")).unwrap(), parse(&new("tiny-garden")).unwrap());
        assert_eq!((first.title.as_str(), first.players, first.id.len()), ("Tiny Garden", 1, 16));
        assert_ne!(first.id, second.id);
        assert_eq!(["Zoé's  Garden 2!", "", "../x"].map(file_name), ["zoé-s-garden-2", "game", "x"]);
    }
}
