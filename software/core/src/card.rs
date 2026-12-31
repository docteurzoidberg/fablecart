//! `cart.txt`: what the console and its page must know about a game. One `key=value` per line.

use crate::TURNS_PER_SECOND;

pub const CARD: &str = "cart.txt";
pub const MAX_PLAYERS: u32 = 4;
/// Characters of a description, in each language.
pub const MAX_DESCRIPTION: usize = 160;
/// Far more than the languages of any site: a hostile card does not fill a page.
const MAX_LANGUAGES: usize = 40;
const KEYS: &str = "id, title, author, description.LANGUAGE (such as description.fr), languages, players, fps, mouse, debug, icon, cover, source and category";

/// Where a site puts the game.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Category {
    #[default]
    Game,
    /// It shows an ability of the console.
    Demo,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// Random, given once by the tools: saves of the players belong to it.
    pub id: String,
    pub title: String,
    pub author: String,
    /// One short sentence for sites and menus, after its language: `fr`, `pt-BR`. In the order of the card: the author begins with their own. The
    /// language is empty in the cards written before there were several.
    pub descriptions: Vec<(String, String)>,
    /// Those of the texts of the game, the one of the author first: `language` gives one of them. Empty when the game does not tell.
    pub languages: Vec<String>,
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
    pub category: Category,
}

/// Version of the console that made a cartridge, among its files. The star keeps it apart from those of the game.
pub const MADE_WITH: &str = "*console";

impl Card {
    fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let yes = |value: &str| match value {
            "yes" => Ok(true),
            "no" => Ok(false),
            _ => Err(format!("{key} must be yes or no, got \"{value}\"")),
        };
        if let Some(language) = key.strip_prefix("description").and_then(|rest| if rest.is_empty() { Some(rest) } else { rest.strip_prefix('.') }) {
            return self.describe(language, value, key.ends_with('.'));
        }
        match key {
            "id" if value.len() <= 64 && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') => self.id = value.into(),
            "id" => return Err("an id has at most 64 letters, digits and -. Remove the line to get a new one".into()),
            "title" => self.title = value.into(),
            "author" => self.author = value.into(),
            "icon" => self.icon = value.into(),
            "cover" => self.cover = value.into(),
            "source" => match value {
                "open" => self.open_source = true,
                "hidden" => self.open_source = false,
                _ => return Err(format!("source must be hidden or open, got \"{value}\"")),
            },
            "category" => match value {
                "game" => self.category = Category::Game,
                "demo" => self.category = Category::Demo,
                _ => return Err(format!("category must be game or demo, got \"{value}\"")),
            },
            "languages" => self.speak(value)?,
            "mouse" => self.mouse = yes(value)?,
            "debug" => self.debug = yes(value)?,
            "fps" => match value {
                "60" => self.fps = TURNS_PER_SECOND,
                "30" => self.fps = TURNS_PER_SECOND / 2,
                _ => return Err(format!("fps must be 60 or 30, got \"{value}\"")),
            },
            "players" => {
                let players = value.parse().ok().filter(|p| (1..=MAX_PLAYERS).contains(p));
                self.players = players.ok_or_else(|| format!("players must be a number from 1 to {MAX_PLAYERS}, got \"{value}\""))?;
            }
            _ => return Err(format!("unknown key \"{key}\": use {KEYS}")),
        }
        Ok(())
    }

    fn speak(&mut self, value: &str) -> Result<(), String> {
        let languages: Vec<String> = value.split(',').map(str::trim).filter(|language| !language.is_empty()).map(str::to_owned).collect();
        if let Some(wrong) = languages.iter().find(|language| !is_language(language)) {
            return Err(format!("\"{wrong}\" is not the code of a language: write languages=fr,en"));
        }
        if let Some(twice) = languages.iter().enumerate().find(|(index, language)| languages[..*index].contains(language)) {
            return Err(format!("the language {} is written twice", twice.1));
        }
        if languages.len() > MAX_LANGUAGES {
            return Err(format!("a game has at most {MAX_LANGUAGES} languages"));
        }
        self.languages = languages;
        Ok(())
    }

    fn describe(&mut self, language: &str, value: &str, unnamed: bool) -> Result<(), String> {
        if unnamed || !language.is_empty() && !is_language(language) {
            return Err(format!("\"{language}\" is not the code of a language: write description.fr, description.en or description.pt-BR"));
        }
        let length = value.chars().count();
        if length > MAX_DESCRIPTION {
            return Err(format!("a description has at most {MAX_DESCRIPTION} characters, got {length}: one short sentence is enough"));
        }
        if self.descriptions.iter().any(|(other, _)| other == language) {
            return Err("this description is already written above: one line for each language".into());
        }
        if self.descriptions.len() == MAX_LANGUAGES {
            return Err(format!("a card has at most {MAX_LANGUAGES} descriptions"));
        }
        // An empty line of a new card says nothing.
        if !value.is_empty() {
            self.descriptions.push((language.into(), value.into()));
        }
        Ok(())
    }

    /// For a reader of `language`: theirs, or the same one from another country, or the first one written. Empty when the author wrote none.
    pub fn description(&self, language: &str) -> &str {
        let name = |language: &str| language.split('-').next().unwrap_or_default().to_owned();
        let found = self.descriptions.iter().find(|(l, _)| l == language).or_else(|| self.descriptions.iter().find(|(l, _)| name(l) == name(language)));
        found.or(self.descriptions.first()).map_or("", |(_, text)| text)
    }
}

/// `fr`, `pt-BR`.
fn is_language(code: &str) -> bool {
    let (name, region) = code.split_once('-').unwrap_or((code, "XX"));
    (2..=3).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_lowercase()) && (2..=8).contains(&region.len()) && region.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The lines that say something, with their number. A line without `=` has no value.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str, Option<&str>)> {
    let lines = text.trim_start_matches('\u{feff}').lines().map(str::trim).enumerate();
    lines.filter(|(_, line)| !line.is_empty() && !line.starts_with('#')).map(|(index, line)| match line.split_once('=') {
        Some((key, value)) => (index + 1, key.trim(), Some(value.trim())),
        None => (index + 1, line, None),
    })
}

fn usual() -> Card {
    Card { players: 1, fps: TURNS_PER_SECOND, ..Default::default() }
}

/// For the author of the game: every mistake names its line.
pub fn parse(text: &str) -> Result<Card, String> {
    let mut card = usual();
    for (number, key, value) in lines(text) {
        let set = value.ok_or_else(|| format!("expected key=value, got \"{key}\"")).and_then(|value| card.set(key, value));
        set.map_err(|message| format!("{CARD}:{number}: {message}"))?;
    }
    Ok(card)
}

/// For the player: a later version of the console may have written lines that this one does not know, and the others still count.
pub fn played(text: &str) -> Card {
    let mut card = usual();
    for (_, key, value) in lines(text) {
        let _ = value.map(|value| card.set(key, value));
    }
    card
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
        for (text, expected) in [("title", "cart.txt:1: expected"), ("\nplayers=5", "cart.txt:2: players"), ("id=a b", "an id has"), ("source=no", "source must be hidden or open"), ("fps=50", "fps must be 60 or 30"), ("mouse=1", "mouse must be yes or no"), ("debug=true", "debug must be yes or no"), ("category=puzzle", "category must be game or demo"), ("name=x", "unknown key \"name\""), ("description.french=x", "\"french\" is not the code"), ("description.=x", "not the code"), ("descriptions=x", "unknown key"), ("languages=fr,english", "\"english\" is not the code"), ("languages=fr,en,fr", "fr is written twice"), ("description.fr=a\ndescription.fr=b", "cart.txt:2: this description is already"), (&format!("description={}", "é".repeat(161)), "at most 160 characters, got 161")] {
            assert!(parse(text).unwrap_err().contains(expected), "{text}");
        }
    }

    #[test]
    fn no_language_comes_before_the_one_of_the_author() {
        let card = parse("description.fr=Bonjour\ndescription.en=Hello\ndescription.pt-BR=Oi\ndescription.de=").unwrap();
        for (reader, expected) in [("fr", "Bonjour"), ("en", "Hello"), ("en-GB", "Hello"), ("pt", "Oi"), ("de", "Bonjour"), ("", "Bonjour")] {
            assert_eq!(card.description(reader), expected, "{reader}");
        }
        let old = parse("description=Hello").unwrap();
        assert_eq!((old.description("fr"), Card::default().description("fr")), ("Hello", ""));
    }

    #[test]
    fn a_card_of_a_later_version_keeps_what_is_known() {
        let card = played("title=Later\ngravity=low\nfps=120\nplayers=2\nwords\nmouse=yes");
        assert_eq!(parse("languages= fr , pt-BR,").unwrap().languages, ["fr", "pt-BR"]);
        assert_eq!(card, Card { title: "Later".into(), players: 2, mouse: true, ..usual() });
    }
}
