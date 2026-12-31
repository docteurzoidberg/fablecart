//! Finds the games for the menu, and remembers when each one was played.

use crate::{online, saves};
use console_core::version::{is_later_series, is_version};
use console_core::shell::Game;
use crate::game::{link::Link, wire::{Card, MAX_CART}};
use std::{collections::HashMap, fs, path::{Path, PathBuf}, sync::mpsc::{Receiver, channel}, time::{SystemTime, UNIX_EPOCH}};

/// More would not be a list any more.
const MOST: usize = 200;
/// What only the repository of a player has, from `studio/`.
const STUDIO: &str = ".claude/skills/fablecart-setup/SKILL.md";

/// What `fablecart play` makes in the folder of a game, and plays.
const TRIAL: &str = "out/game.wasm";

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub file: PathBuf,
    /// Its sources are beside it.
    pub yours: bool,
}

impl Found {
    /// The folder of the game, when its sources are here.
    fn folder(&self) -> Option<&Path> {
        self.file.parent()?.parent().filter(|_| self.yours)
    }
}

/// The repository of the player around this folder, or the folder itself.
pub fn root(from: &Path) -> PathBuf {
    from.ancestors().find(|folder| folder.join(STUDIO).is_file()).unwrap_or(from).to_owned()
}

/// The cartridges of a folder, those that a game folder builds in `dist`, or its last trial before that, and the same in `games`, `examples` and `demos`.
/// `online` has the games of the site that stay on this computer.
pub fn find(root: &Path, online: Option<&Path>) -> Vec<Found> {
    let mut found = Vec::new();
    let cartridges = |folder: &Path| sorted(folder).into_iter().filter(|path| path.extension().is_some_and(|e| e == "wasm") && path.is_file()).collect::<Vec<_>>();
    let mut built = |folder: &Path, may_be_yours: bool| {
        let yours = may_be_yours && folder.join("game").is_dir();
        let mut files = cartridges(&folder.join("dist"));
        if yours && files.is_empty() {
            files.extend(Some(folder.join(TRIAL)).filter(|file| file.is_file()));
        }
        found.extend(files.into_iter().map(|file| Found { file, yours }));
    };
    built(root, true);
    for folder in [root.to_owned(), root.join("games"), root.join("examples"), root.join("demos")] {
        // The examples come with the console.
        let may_be_yours = folder.file_name().is_none_or(|name| name != "examples");
        sorted(&folder).iter().filter(|path| path.is_dir()).for_each(|path| built(path, may_be_yours));
    }
    for folder in [root.to_owned(), root.join("games")] {
        found.extend(cartridges(&folder).into_iter().map(|file| Found { file, yours: false }));
    }
    // Those that were downloaded are never the ones that are left out.
    let kept: Vec<_> = online.map(online::kept).unwrap_or_default().into_iter().map(|file| Found { file, yours: false }).collect();
    found.truncate(MOST.saturating_sub(kept.len()));
    found.extend(kept);
    found
}

pub fn sorted(folder: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    paths.sort();
    paths
}

/// When each game was played last: one line for each, `SECONDS PATH`, the last one first.
#[derive(Default)]
pub struct Played {
    file: Option<PathBuf>,
    times: Vec<(u64, PathBuf)>,
}

impl Played {
    pub fn read(file: Option<&Path>) -> Self {
        let text = file.and_then(|file| fs::read_to_string(file).ok()).unwrap_or_default();
        let times = text.lines().filter_map(|line| line.split_once(' ')).filter_map(|(time, path)| Some((time.parse().ok()?, path.into()))).collect();
        Self { file: file.map(Path::to_owned), times }
    }

    /// Its author also plays it from its folder.
    pub fn time(&self, game: &Found) -> Option<u64> {
        let trial = game.folder().map(|folder| folder.join(TRIAL));
        self.times.iter().find(|(_, path)| *path == game.file || Some(path) == trial.as_ref()).map(|(time, _)| *time)
    }

    /// The game is played now.
    pub fn note(&mut self, game: &Path) {
        self.times.retain(|(_, path)| path != game);
        self.times.insert(0, (now(), game.to_owned()));
        self.times.truncate(MOST);
        let Some(file) = &self.file else { return };
        let text: String = self.times.iter().map(|(time, path)| format!("{time} {}\n", path.display())).filter(|line| line.lines().count() == 1).collect();
        saves::keep(file, text.as_bytes()).unwrap_or_else(|e| eprintln!("{}: {e}", file.display()));
    }
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

/// The last one played first, then those of the player, then the others by the name of their file.
pub fn sort(found: &mut [Found], played: &Played) {
    found.sort_by_key(|one| (std::cmp::Reverse(played.time(one)), !one.yours, one.file.file_stem().map(|name| name.to_ascii_lowercase())));
}

/// What a cartridge says of itself, or why it cannot be played.
pub type About = Result<Card, String>;

/// Reads the cards of these files on the side, each in a closed process of its own: a hostile one tells nothing about the others.
pub fn describe(files: Vec<PathBuf>) -> Receiver<(PathBuf, About)> {
    let (to, from) = channel();
    std::thread::spawn(move || {
        for file in files {
            let about = card(&file);
            if to.send((file, about)).is_err() {
                return;
            }
        }
    });
    from
}

fn card(file: &Path) -> About {
    if fs::metadata(file).map_err(|e| e.to_string())?.len() > MAX_CART as u64 {
        return Err("this file is too long to be a game".into());
    }
    let cart = fs::read(file).map_err(|e| e.to_string())?;
    if !cart.starts_with(b"\0asm") {
        return Err("this file is not a game".into());
    }
    Link::start("none").map_err(|e| e.to_string())?.card(cart)
}

/// The names of the days come from the window, which knows where the player lives.
pub fn game(found: &Found, about: Option<&About>, played: String, own: &str) -> Game {
    let named = found.folder().filter(|folder| folder.join(TRIAL) == found.file).unwrap_or(&found.file);
    let name = named.file_stem().unwrap_or_default().to_string_lossy().replace(['-', '_'], " ");
    let mut game = Game { title: name, played, yours: found.yours, ..Default::default() };
    match about {
        None => {}
        Some(Err(why)) => game.problem = Some(why.clone()),
        Some(Ok(card)) => {
            if !card.title.trim().is_empty() {
                game.title = card.title.clone();
            }
            (game.author, game.players, game.cover) = (card.author.clone(), card.players, card.cover.clone());
            game.later = Some(card.made_with.clone()).filter(|made| is_version(made) && is_later_series(made, own));
        }
    }
    game
}

/// The cards already read, as long as the files stay the same.
#[derive(Default)]
pub struct Known(HashMap<PathBuf, (Option<SystemTime>, About)>);

impl Known {
    fn date(file: &Path) -> Option<SystemTime> {
        fs::metadata(file).and_then(|about| about.modified()).ok()
    }

    pub fn get(&self, file: &Path) -> Option<&About> {
        self.0.get(file).filter(|(date, _)| *date == Self::date(file)).map(|(_, about)| about)
    }

    pub fn keep(&mut self, file: PathBuf, about: About) {
        self.0.insert(file.clone(), (Self::date(&file), about));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_are_found_and_the_last_one_comes_first() {
        let root = std::env::temp_dir().join(format!("fablecart-library-{}", std::process::id()));
        for file in ["games/cat/dist/cat.wasm", "games/cat/game/src/main.ts", "games/cat/out/game.wasm", "examples/rock/dist/rock.wasm", "examples/rock/game/cart.txt", "games/received.wasm", "games/draft/game/src/lib.rs", "games/draft/out/game.wasm", "alone.wasm", STUDIO] {
            fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
            fs::write(root.join(file), "").unwrap();
        }
        assert_eq!(super::root(&root.join("games/cat/game")), root);
        let mut found = find(&root, None);
        let names = |found: &[Found]| found.iter().map(|f| f.file.file_stem().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
        let place = root.join("data/played.txt");
        let mut played = Played::read(Some(&place));
        sort(&mut found, &played);
        assert_eq!(names(&found), ["cat", "game", "alone", "received", "rock"]);
        assert_eq!(found.iter().filter(|f| f.yours).count(), 2);
        assert_eq!(game(&found[1], None, String::new(), "0.1.1").title, "draft");
        played.note(&root.join("games/cat/out/game.wasm"));
        played.note(&root.join("examples/rock/dist/rock.wasm"));
        played.note(&root.join("two\nlines.wasm"));
        let again = Played::read(Some(&place));
        assert_eq!(again.times.len(), 2);
        assert!(again.time(&found[0]).is_some() && again.time(&found[1]).is_none());
        assert!(again.times[0].1.ends_with("rock.wasm"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_card_becomes_a_line_of_the_list() {
        let found = Found { file: "x/my-game.wasm".into(), yours: true };
        assert_eq!(game(&found, None, String::new(), "0.1.1").title, "my game");
        let card = |made_with: &str| Ok(Card { title: "Cat".into(), players: 2, made_with: made_with.into(), ..Default::default() });
        assert_eq!(game(&found, Some(&card("0.1.9")), String::new(), "0.1.1").later, None);
        assert_eq!(game(&found, Some(&card("0.2.0")), String::new(), "0.1.1").later.as_deref(), Some("0.2.0"));
        assert_eq!(game(&found, Some(&card("0.2.0 or so")), String::new(), "0.1.1").later, None);
        assert_eq!(game(&found, Some(&Err("no".into())), String::new(), "0.1.1").problem.as_deref(), Some("no"));
    }
}
