//! The games of the site: its list, their covers and the games themselves. Everything is asked on the side: the menu never waits. What comes from the site is not trusted more than a cartridge that was received.

use crate::{game::link::Link, library, saves};
use console_core::{shell::{Cover, Game, Kept, Offer, Shell, Want}, version::{is_later_series, is_version}};
use net::{Failure, Web};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}, mpsc::{Receiver, Sender, channel}}};

/// More is not a list that a person reads.
const MOST: usize = 480;
const MAX_LIST: u64 = 1 << 20;
const MAX_COVER: u64 = 1 << 20;
/// The site takes no longer game.
const MAX_GAME: u64 = 8 << 20;
const CONNECTION: &str = "Look at your connection, or try again later.";

/// The site, and where its games stay on this computer.
#[derive(Clone)]
pub struct Site {
    address: String,
    folder: PathBuf,
    web: Web,
}

/// A game of the list, with what the menu does not show.
#[derive(Clone, Debug, PartialEq)]
struct Listed {
    offer: Offer,
    id: String,
    sha256: String,
    size: u64,
    /// Paths on the site.
    game: String,
    cover: Option<String>,
}

enum Answer {
    List(Result<Vec<Listed>, String>),
    Cover(usize, Option<Cover>),
    Game(Result<(), String>),
}

/// Stops its work when it is dropped.
struct Job(Arc<AtomicBool>);

impl Drop for Job {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub struct Online {
    site: Site,
    /// Language of the player, for the descriptions.
    listed: Vec<Listed>,
    /// Those whose cover was asked for once.
    seen: HashSet<usize>,
    /// The list or a game. A new one stops the last one, and its answers have another number.
    work: Option<Job>,
    cover: Option<Job>,
    turn: usize,
    percent: Arc<AtomicUsize>,
    to: Sender<(usize, Answer)>,
    from: Receiver<(usize, Answer)>,
}

impl Site {
    pub fn new(address: &str, folder: &Path) -> Result<Self, String> {
        let address = net::site(address)?;
        // Two sites may give the same id to two games.
        let folder = folder.join(address.split_once("://").map_or("", |(_, host)| host).replace(':', "_"));
        Ok(Self { web: Web::new(&address, 0), address, folder })
    }

    fn place(&self, id: &str) -> PathBuf {
        self.folder.join(format!("{id}.wasm"))
    }

    fn kept(&self, id: &str, sha256: &str) -> Kept {
        match fs::read(self.place(id)) {
            Err(_) => Kept::No,
            Ok(file) if fingerprint(&file) == sha256 => Kept::Same,
            Ok(_) => Kept::Old,
        }
    }

    /// `path` stays on this site: a list cannot send the console elsewhere.
    fn fetch(&self, path: &str, limit: u64, stop: &AtomicBool, progress: impl Fn(u64)) -> Result<Vec<u8>, Failure> {
        self.web.get(&format!("{}{path}", self.address), limit, stop, progress)
    }

    fn list(&self, language: &str, stop: &AtomicBool) -> Result<Vec<Listed>, Failure> {
        let mut all: Vec<Listed> = Vec::new();
        let (mut page, mut pages) = (1, 1);
        while page <= pages && all.len() < MOST {
            let bytes = self.fetch(&format!("/api/v1/games?page={page}"), MAX_LIST, stop, |_| {})?;
            // A page of a hotel or of an airport answers to everything.
            let answer: Value = serde_json::from_slice(&bytes).map_err(|e| Failure::Silent(e.to_string()))?;
            let games = answer["games"].as_array().ok_or_else(|| Failure::Silent("this is not a list of games".into()))?;
            for one in games.iter().filter_map(|game| self.read(game, language)) {
                // A game published meanwhile pushes the others to the next page.
                if all.iter().all(|other| other.id != one.id) {
                    all.push(one);
                }
            }
            pages = answer["pages"].as_u64().unwrap_or(1).min(MOST as u64);
            page += 1;
        }
        all.truncate(MOST);
        Ok(all)
    }

    /// Nothing for a game that this console would not know how to take.
    fn read(&self, game: &Value, language: &str) -> Option<Listed> {
        let text = |key: &str| game[key].as_str().unwrap_or_default().chars().filter(|c| !c.is_control()).take(200).collect::<String>();
        // The address of the site is the one that the player has chosen, whatever name it gives itself.
        let path = |key: &str| {
            let (_, rest) = game[key].as_str()?.split_once("://")?;
            let path = &rest[rest.find('/')?..];
            let plain = path.len() <= 300 && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-_.%~".contains(&b)) && !path.contains("..");
            plain.then(|| path.to_owned())
        };
        let (id, sha256) = (text("id"), text("sha256").to_ascii_lowercase());
        let safe = !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !safe || sha256.len() != 64 || text("title").trim().is_empty() {
            return None;
        }
        let made = text("madeWith");
        let shown = Game {
            title: text("title"),
            author: Some(text("author")).filter(|author| !author.trim().is_empty()).unwrap_or_else(|| text("player")),
            players: game["players"].as_u64().unwrap_or(1).clamp(1, 4) as u32,
            later: Some(made).filter(|made| is_version(made) && is_later_series(made, crate::version())),
            ..Default::default()
        };
        let offer = Offer { game: shown, description: description(game, language), kept: self.kept(&id, &sha256) };
        Some(Listed { offer, id, sha256, size: game["size"].as_u64().unwrap_or(0).max(1), game: path("game")?, cover: path("cover") })
    }

    /// Keeps the game only when it is the one of the list.
    fn get(&self, one: &Listed, stop: &AtomicBool, percent: &AtomicUsize) -> Result<(), String> {
        let told = |failure| match failure {
            Failure::Code(404 | 410) => "this game is no longer on the site",
            Failure::TooLong => "this file is too long to be a game",
            Failure::Code(_) | Failure::Silent(_) | Failure::Stopped => "the site does not answer. Try again",
        };
        let bytes = self.fetch(&one.game, MAX_GAME, stop, |now| percent.store((now * 100 / one.size) as usize, Ordering::Relaxed)).map_err(told)?;
        if fingerprint(&bytes) != one.sha256 {
            return Err("this game has just changed. Go back, then open online again".into());
        }
        if stop.load(Ordering::Relaxed) {
            return Err(String::new());
        }
        saves::keep(&self.place(&one.id), &bytes).map_err(|_| "this game cannot be written on this computer".into())
    }
}

fn fingerprint(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// In the language of the player, or else in English, the one of the menus, or else as its author wrote it first.
fn description(game: &Value, languages: &str) -> String {
    let all: Vec<(&str, &str)> = game["descriptions"].as_array().into_iter().flatten().filter_map(|one| Some((one["language"].as_str()?, one["text"].as_str()?))).collect();
    let name = |language: &str| language.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
    let found = languages.split(',').chain(["en"]).find_map(|wanted| all.iter().find(|(own, _)| name(own) == name(wanted)));
    let text = found.map(|(_, text)| *text).or(game["description"].as_str()).unwrap_or_default();
    text.chars().filter(|c| !c.is_control()).take(160).collect()
}

impl Online {
    pub fn new(site: Site) -> Self {
        let (to, from) = channel();
        Self { site, listed: Vec::new(), seen: HashSet::new(), work: None, cover: None, turn: 0, percent: Arc::default(), to, from }
    }

    /// The file of a game of the list that is on this computer.
    pub fn file(&self, index: usize) -> Option<PathBuf> {
        self.listed.get(index).map(|one| self.site.place(&one.id))
    }

    fn start(&self, turn: usize, work: impl FnOnce(&Site, &AtomicBool) -> Answer + Send + 'static) -> Job {
        let (stop, site, to) = (Arc::new(AtomicBool::new(false)), self.site.clone(), self.to.clone());
        let job = Job(stop.clone());
        std::thread::spawn(move || {
            let _ = to.send((turn, work(&site, &stop)));
        });
        job
    }

    /// Before each picture: gives the menu what came, and asks for what the player wants. `languages` are those that they read.
    pub fn turn(&mut self, shell: &mut Shell, languages: &str) {
        while let Ok((turn, answer)) = self.from.try_recv() {
            if let Answer::Cover(..) = answer {
                self.cover = None;
            } else {
                self.work = self.work.take().filter(|_| turn != self.turn);
            }
            // What was asked before the player went away.
            if turn == self.turn {
                self.give(shell, answer);
            }
        }
        match shell.wanted() {
            Some(Want::List) => {
                self.begin();
                self.listed.clear();
                self.seen.clear();
                let languages = languages.to_owned();
                self.work = Some(self.start(self.turn, move |site, stop| Answer::List(site.list(&languages, stop).map_err(|_| CONNECTION.into()))));
            }
            Some(Want::Get(index)) => {
                self.begin();
                self.percent = Arc::default();
                if let Some(one) = self.listed.get(index).cloned() {
                    let percent = self.percent.clone();
                    self.work = Some(self.start(self.turn, move |site, stop| Answer::Game(site.get(&one, stop, &percent))));
                } else {
                    shell.lost("this game is no longer in the list");
                }
            }
            Some(Want::Nothing) => self.begin(),
            None => {}
        }
        shell.progress(self.percent.load(Ordering::Relaxed) as u32);
        if let Some(index) = shell.looks_at().filter(|index| self.cover.is_none() && !self.seen.contains(index)) {
            self.seen.insert(index);
            if let Some(path) = self.listed.get(index).and_then(|one| one.cover.clone()) {
                self.cover = Some(self.start(self.turn, move |site, stop| {
                    let file = site.fetch(&path, MAX_COVER, stop, |_| {}).ok();
                    // Read in a closed process: it comes from somebody else.
                    Answer::Cover(index, file.and_then(|file| Link::start("none").ok()?.cover(file).ok()?))
                }));
            }
        }
    }

    /// Whatever was asked before has no use any more.
    fn begin(&mut self) {
        self.turn += 1;
        (self.work, self.cover) = (None, None);
    }

    fn give(&mut self, shell: &mut Shell, answer: Answer) {
        match answer {
            Answer::List(Ok(listed)) => {
                shell.offer(listed.iter().map(|one| one.offer.clone()).collect());
                self.listed = listed;
            }
            Answer::List(Err(why)) => shell.silent(&why),
            Answer::Cover(index, cover) => {
                if let Some(cover) = cover {
                    shell.set_offer_cover(index, cover);
                }
            }
            Answer::Game(Ok(())) => shell.arrived(),
            Answer::Game(Err(why)) => shell.lost(&why),
        }
    }
}

/// The games of every site that stay on this computer.
pub fn kept(folder: &Path) -> Vec<PathBuf> {
    library::sorted(folder).iter().filter(|site| site.is_dir()).flat_map(|site| library::sorted(site)).filter(|file| file.extension().is_some_and(|e| e == "wasm")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use console_core::MouseInput;
    use std::{collections::HashMap, io::{BufRead, BufReader, Write}, net::TcpListener, sync::Mutex, time::{Duration, Instant}};

    type Files = Arc<Mutex<HashMap<String, (u16, Vec<u8>)>>>;

    /// A small site. A code of 0 never answers.
    fn serve() -> (String, Files) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = format!("http://localhost:{}", listener.local_addr().unwrap().port());
        let files = Files::default();
        let served = files.clone();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let served = served.clone();
                std::thread::spawn(move || {
                    let lines: Vec<String> = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|line| !line.is_empty()).collect();
                    let path = lines[0].split(' ').nth(1).unwrap().to_owned();
                    let (code, body) = served.lock().unwrap().get(&path).cloned().unwrap_or((404, Vec::new()));
                    if code == 0 {
                        std::thread::sleep(Duration::from_secs(60));
                    }
                    let place = if code == 302 { "Location: /elsewhere\r\n" } else { "" };
                    let _ = stream.write_all(format!("HTTP/1.1 {code} x\r\n{place}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
                    let _ = stream.write_all(&body);
                });
            }
        });
        (address, files)
    }

    fn folder(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("fablecart-online-{name}-{}", std::process::id()))
    }

    fn game(id: &str, file: &[u8]) -> Value {
        serde_json::json!({
            "id": id, "title": format!("Game {id}"), "player": "nora", "author": "", "description": "Joue.", "players": 9, "madeWith": "99.0.0",
            "descriptions": [{ "language": "fr", "text": "Joue." }, { "language": "en", "text": "Play." }],
            "sha256": fingerprint(file), "size": file.len(), "game": format!("https://elsewhere.example.org/u/{id}/game.wasm"), "cover": null,
        })
    }

    fn put(files: &Files, path: &str, code: u16, body: impl Into<Vec<u8>>) {
        files.lock().unwrap().insert(path.into(), (code, body.into()));
    }

    fn page(files: &Files, page: u32, pages: u32, games: &[Value]) {
        put(files, &format!("/api/v1/games?page={page}"), 200, serde_json::json!({ "pages": pages, "games": games }).to_string());
    }

    const GO: AtomicBool = AtomicBool::new(false);

    #[test]
    fn the_whole_list_comes_once_and_wrong_games_are_left_out() {
        let (address, files) = serve();
        let folder = folder("list");
        let site = Site::new(&address, &folder).unwrap();
        let mut elsewhere = game("up", b"x");
        elsewhere["game"] = "https://x/../../secret".into();
        page(&files, 1, 2, &[game("one", b"1"), game("../bad", b"2"), elsewhere, serde_json::json!(7)]);
        page(&files, 2, 2, &[game("one", b"1"), game("two", b"2")]);
        fs::create_dir_all(&site.folder).unwrap();
        fs::write(site.place("one"), b"1").unwrap();
        fs::write(site.place("two"), b"older").unwrap();
        let list = site.list("fr-CA", &GO).unwrap();
        assert_eq!(list.iter().map(|one| (one.id.as_str(), one.offer.kept)).collect::<Vec<_>>(), [("one", Kept::Same), ("two", Kept::Old)]);
        let Offer { game, description, .. } = &list[0].offer;
        assert_eq!((game.author.as_str(), game.players, game.later.as_deref(), description.as_str()), ("nora", 4, Some("99.0.0"), "Joue."));
        // Whatever the list says, the game comes from the site that the player has chosen.
        assert_eq!(list[0].game, "/u/one/game.wasm");
        assert_eq!(site.list("de", &GO).unwrap()[0].offer.description, "Play.");
        assert_eq!(kept(&folder).len(), 2);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_game_is_only_kept_whole_and_right() {
        let (address, files) = serve();
        let folder = folder("game");
        let site = Site::new(&address, &folder).unwrap();
        let one = site.read(&game("one", b"right"), "").unwrap();
        let get = || site.get(&one, &GO, &AtomicUsize::new(0));
        let path = "/u/one/game.wasm";
        put(&files, "/elsewhere", 200, *b"right");
        for (code, body, why) in [(410, &b"gone"[..], "no longer"), (302, b"", "does not answer"), (500, b"", "does not answer"), (200, b"another", "just changed"), (200, &vec![0; 9 << 20], "too long")] {
            put(&files, path, code, body);
            assert!(get().unwrap_err().contains(why), "{code} {why}: {:?}", get());
            assert_eq!(kept(&folder), Vec::<PathBuf>::new());
        }
        put(&files, path, 200, *b"right");
        get().unwrap();
        assert_eq!(fs::read(site.place("one")).unwrap(), b"right");
        // Nothing half done stays there.
        assert_eq!(fs::read_dir(&site.folder).unwrap().count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    /// Turns the menu until `ready`, as the window does.
    fn until(online: &mut Online, shell: &mut Shell, ready: impl Fn(&Shell) -> bool) {
        let begin = Instant::now();
        while !ready(shell) {
            let turn = Instant::now();
            online.turn(shell, "");
            shell.turn(0, MouseInput::default());
            assert!(turn.elapsed() < Duration::from_millis(500), "the menu waits");
            assert!(begin.elapsed() < Duration::from_secs(20), "nothing comes");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_site_that_says_nothing_never_stops_the_menu() {
        let (address, files) = serve();
        let folder = folder("silent");
        let mut shell = Shell::new("0.2.0", "");
        let mut online = Online::new(Site::new(&address, &folder).unwrap());
        let press = |shell: &mut Shell, button: u32| {
            shell.turn(1 << button, MouseInput::default());
            shell.turn(0, MouseInput::default());
        };
        put(&files, "/api/v1/games?page=1", 0, "");
        [4, 3, 4].into_iter().for_each(|button| press(&mut shell, button));
        online.turn(&mut shell, "");
        assert!(online.work.is_some());
        press(&mut shell, 5);
        online.turn(&mut shell, "");
        assert!(online.work.is_none());
        page(&files, 1, 1, &[game("one", b"1")]);
        press(&mut shell, 4);
        until(&mut online, &mut shell, |shell| shell.offers().len() == 1);
        assert_eq!(online.file(0), Some(online.site.place("one")));
        // Looking at the list writes nothing.
        assert!(!folder.exists());
    }
}
