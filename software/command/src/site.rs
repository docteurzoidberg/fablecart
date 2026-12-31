//! The account of the player on the site, and the games that they send there. Every address is under `/api/v1`.

use crate::{card, failure, install::{Home, ask, tool}, places, play_alone, test, tests};
use serde_json::{Value, json};
use std::{fs, io::{IsTerminal, Write}, path::Path, process::{Command, Stdio}};

/// The site is not open yet. Its address goes here, and nowhere else.
const SITE: Option<&str> = None;
/// Characters of a title or an author. The site refuses more.
const MAX_NAME: usize = 60;
/// What was built and played, then sent. Its name is plain, for programs that do not read every letter in a path.
const SENT: &str = "out/publish/game.wasm";
const LATER: &str = "Try again later: sending the same game twice changes nothing";

struct Account {
    site: String,
    key: String,
}

/// The key only travels encrypted, except towards this computer.
fn address(given: &str) -> Result<String, String> {
    let site = given.trim_end_matches('/');
    let plain = |host: &str| !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:".contains(c));
    let here = |host: &str| ["localhost", "127.0.0.1"].contains(&host.split(':').next().unwrap_or_default());
    let right = match site.split_once("://") {
        Some(("https", host)) => plain(host),
        Some(("http", host)) => plain(host) && here(host),
        _ => false,
    };
    if right { Ok(site.into()) } else { Err(format!("{given} is not the address of a site: https://NAME, or http://localhost:PORT for a trial")) }
}

fn plain_key(text: &str) -> Option<String> {
    let key = text.trim();
    (key.len() >= 10 && key.len() <= 64 && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).then(|| key.to_owned())
}

impl Account {
    fn file() -> Result<std::path::PathBuf, String> {
        Ok(Home::find()?.data().join("account.json"))
    }

    fn read() -> Result<Self, String> {
        let login = || format!("no key of the site on this computer: ask the player to run `{} login` in their own terminal", places::typed());
        let text = fs::read_to_string(Self::file()?).map_err(|_| login())?;
        let kept: Value = serde_json::from_str(&text).map_err(|_| login())?;
        let word = |name: &str| kept[name].as_str().ok_or_else(login);
        Ok(Self { site: address(word("site")?)?, key: plain_key(word("key")?).ok_or_else(login)? })
    }

    /// Only the player can read this file.
    fn keep(&self) -> Result<(), String> {
        let file = Self::file()?;
        let error = |e: std::io::Error| format!("{}: {e}", file.display());
        fs::create_dir_all(file.parent().unwrap_or(&file)).map_err(error)?;
        let _ = fs::remove_file(&file);
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(&file).and_then(|mut f| writeln!(f, "{:#}", json!({ "site": self.site, "key": self.key }))).map_err(error)
    }

    /// Asks the site with curl, which knows the certificates of the system. The key goes through its input: other programs see the arguments.
    fn call(&self, path: &str, cartridge: Option<&str>) -> Result<Value, Value> {
        let error = |e: String| failure("publish", e);
        let protocol = if self.site.starts_with("https:") { "=https" } else { "=http" };
        let mut curl = Command::new(tool("curl"));
        // -q first: the settings of the user could follow a redirection, or write the key somewhere. No redirection is followed.
        curl.args(["-q", "-sS", "--proto", protocol, "--connect-timeout", "20", "--max-time", "300", "-w", "\n%{http_code}", "--config", "-"]);
        if let Some(file) = cartridge {
            curl.args(["-H", "Content-Type: application/wasm", "--data-binary", &format!("@{file}")]);
        }
        curl.arg(format!("{}/api/v1{path}", self.site)).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = curl.spawn().map_err(|_| error("curl is needed to talk to the site: ask the player before installing it".into()))?;
        // Closed at the end of this line, or curl would wait.
        let told = child.stdin.take().map(|mut input| writeln!(input, "header = \"Authorization: Bearer {}\"", self.key));
        let output = child.wait_with_output().map_err(|e| error(e.to_string()))?;
        let text = String::from_utf8_lossy(&output.stdout);
        let (body, code) = text.rsplit_once('\n').unwrap_or_default();
        let answer = serde_json::from_str::<Value>(body).ok().filter(Value::is_object);
        // A refusal may arrive before everything was sent: curl then complains, but the answer is there.
        match (code.parse::<u16>().unwrap_or(0), answer) {
            (200..=299, Some(answer)) => Ok(answer),
            (code @ 400..=499, Some(answer)) => {
                let mut refused = error(answer["message"].as_str().map_or_else(|| format!("the site refused, with the code {code}"), str::to_owned));
                refused["reason"] = answer["data"]["reason"].clone();
                Err(refused)
            }
            (0, _) => {
                let why = if matches!(told, Some(Err(_))) { "curl stopped".into() } else { String::from_utf8_lossy(&output.stderr).trim().to_owned() };
                Err(error(format!("{} does not answer: {why}. {LATER}", self.site)))
            }
            (code, _) => Err(error(format!("{} is out of order, with the code {code}. {LATER}", self.site))),
        }
    }
}

/// The player types their key, which is not shown and never goes through an agent.
pub fn login(site: Option<&str>) -> Result<Value, Value> {
    let error = |e: String| failure("login", e);
    let site = site.or(SITE).ok_or_else(|| error("the site of Fablecart is not open yet. For a trial, give an address: login --site http://localhost:3000".into()))?;
    let site = address(site).map_err(error)?;
    if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
        let command = if Some(site.as_str()) == SITE { String::new() } else { format!(" --site {site}") };
        return Err(error(format!("only the player can do this: ask them to run `{} login{command}` in their own terminal, and to type their key there. Never ask them for the key", places::typed())));
    }
    let typed = rpassword::prompt_password(format!("Your key for {site} (it is not shown): ")).map_err(|e| error(e.to_string()))?;
    let key = plain_key(&typed).ok_or_else(|| error("this is not a key: letters and digits, as in ABCDE-12345-…".into()))?;
    let account = Account { site, key };
    let player = account.call("/player", None).map_err(|mut refused| {
        refused["step"] = json!("login");
        refused
    })?;
    account.keep().map_err(error)?;
    Ok(json!({ "ok": true, "player": player["name"], "site": account.site, "note": "the key is kept on this computer, for you alone: logout forgets it" }))
}

pub fn logout() -> Result<Value, Value> {
    let error = |e: String| failure("logout", e);
    let file = Account::file().map_err(error)?;
    match fs::remove_file(&file) {
        Ok(()) => Ok(json!({ "ok": true, "note": "the key is forgotten here. It still works elsewhere, until the site gives you another one" })),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({ "ok": true, "note": "no key was kept here" })),
        Err(e) => Err(error(format!("{}: {e}", file.display()))),
    }
}

/// What the site asks of a card, besides the rules of the console.
fn check_names(card: &console_core::card::Card) -> Result<(), String> {
    if !card.title.chars().any(char::is_alphanumeric) {
        return Err(format!("{}: the title needs a letter or a digit", card::FILE));
    }
    let long = [("title", &card.title), ("author", &card.author)].into_iter().find(|(_, text)| text.chars().count() > MAX_NAME);
    long.map_or(Ok(()), |(key, text)| Err(format!("{}: {key} has at most {MAX_NAME} characters on the site, got {}", card::FILE, text.chars().count())))
}

/// The tests of the game, then its last cartridge: the site never plays what it receives.
fn try_game() -> Result<Value, Value> {
    let error = |e: String| failure("publish", e);
    let described = fs::read_to_string(tests::FILE).ok().is_some_and(|text| tests::parse(&text).map_or(true, |list| !list.is_empty()));
    let mut passed = json!(0);
    if described {
        let report = test(&[]).map_err(|report| {
            let mut refused = error(report["error"].as_str().map_or_else(|| format!("nothing was sent, tests that failed: {}", report["failed"]), |e| format!("nothing was sent: {e}")));
            refused["tests"] = report["tests"].clone();
            refused
        })?;
        passed = report["passed"].clone();
    }
    let mut built = crate::publish()?;
    let folder = Path::new(SENT).parent().unwrap_or(Path::new("out"));
    fs::create_dir_all(folder).and_then(|()| fs::copy(built["publish"].as_str().unwrap_or_default(), SENT)).map_err(|e| error(e.to_string()))?;
    play_alone(Path::new(SENT), vec![], &["--frames".into(), "600".into()], folder)
        .map_err(|report| error(format!("nothing was sent, the game stops: {}", report["error"].as_str().unwrap_or("without a message"))))?;
    built["passed"] = passed;
    Ok(built)
}

pub fn publish(agreed: Option<&str>) -> Result<Value, Value> {
    let error = |e: String| failure("publish", e);
    let account = Account::read().map_err(error)?;
    card::complete().map_err(error)?;
    let title = card::read().and_then(|card| check_names(&card).map(|()| card.title)).map_err(error)?;
    // A key that no longer works is told before the tests, which may last.
    let player = account.call("/player", None)?;
    let built = try_game()?;
    let trial = account.call("/games/trial", Some(SENT))?;
    let place = trial["address"].as_str().unwrap_or_default().to_owned();
    let answer = |sent: bool, state: &Value, more: (&str, Value)| {
        let mut answer = json!({ "ok": true, "sent": sent, "state": state, "title": title, "player": player["name"], "address": place, "tests_passed": built["passed"], "warnings": built["warnings"] });
        answer[more.0] = more.1;
        answer
    };
    match trial["state"].as_str() {
        Some("unchanged") => return Ok(answer(false, &trial["state"], ("note", json!("this version is already on the site")))),
        Some("updated") => {}
        // Its address is given for ever, and everyone will see it.
        _ if agreed == Some(place.as_str()) => {}
        _ if agreed.is_some() => return Err(error(format!("nothing was sent: the address would be {place}, and not the one that was agreed to. Show it to the player"))),
        _ => match ask(&format!("{title} will be open to everyone at this address, which never changes:\n  {place}\nPublish it? yes or no:")).as_deref() {
            Some("yes" | "y") => {}
            Some(_) => return Ok(answer(false, &json!("refused"), ("note", json!("nothing was sent")))),
            None => {
                let next = format!("nothing was sent yet. Show this address to the player: it never changes, and everyone will see the game. After their agreement, run publish --agreed {place}");
                return Ok(answer(false, &trial["state"], ("next", json!(next))));
            }
        },
    }
    let done = account.call("/games", Some(SENT))?;
    let mut sent = answer(true, &done["state"], ("version", done["version"].clone()));
    sent["address"] = done["address"].clone();
    Ok(sent)
}

#[cfg(test)]
mod tests_of_the_site {
    use super::*;

    #[test]
    fn the_key_only_goes_to_a_safe_address() {
        for right in ["https://games.example.org", "http://localhost:3000/", "http://127.0.0.1:80"] {
            assert_eq!(address(right).unwrap(), right.trim_end_matches('/'));
        }
        for wrong in ["http://games.example.org", "https://a@b.org", "http://localhost.example.org", "http://localhost@b.org", "https://", "ftp://localhost", "localhost:3000", "https://a.org/x?y"] {
            assert!(address(wrong).is_err(), "{wrong}");
        }
        assert!(plain_key(" 7K2M9-QX4TR-W8HNB\n").is_some_and(|k| k == "7K2M9-QX4TR-W8HNB"));
        assert!(["short", "7K2M9-QX4TR\"\nurl = x", ""].iter().all(|k| plain_key(k).is_none()));
    }
}
