//! Installs the console for one user, without administrator rights: each version in its own folder, and `current` leads to the one in use.
//! What the games keep for their player is in `data`, which only `uninstall --all --data` removes.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;
#[cfg(unix)]
use unix as system;
#[cfg(windows)]
use windows as system;

use crate::{copy_tree, places::{real, shown, slashes}, version::{OWN, compare, is_version}};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{cmp::Ordering, env, fs, io::{IsTerminal, Write}, path::{Path, PathBuf}, process::Command, sync::atomic::AtomicBool, time::{SystemTime, UNIX_EPOCH}};

const RELEASES: &str = "https://github.com/docteurzoidberg/fablecart/releases";
/// Five times an archive of today.
const MAX_ARCHIVE: u64 = 100 << 20;
#[cfg(unix)]
const MARK: &str = "# Added by fablecart setup";

pub struct Home {
    user: PathBuf,
    root: PathBuf,
}

type Answer<T> = Result<T, String>;

fn at(path: &Path) -> impl Fn(std::io::Error) -> String {
    let path = path.display().to_string();
    move |error| format!("{path}: {error}")
}

/// Asks a person. An agent has no terminal: it reads what to ask in the answer.
pub fn ask(question: &str) -> Option<String> {
    if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
        return None;
    }
    print!("{question} ");
    std::io::stdout().flush().ok()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).ok()?;
    Some(line.trim().to_owned())
}

/// Removes a file or a link that may be absent.
#[cfg(unix)]
fn remove(file: &Path) -> Answer<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(at(file)(error)),
        _ => Ok(()),
    }
}

fn remove_folder(folder: &Path) -> Answer<()> {
    if folder.exists() { retry(|| fs::remove_dir_all(folder)).map_err(at(folder)) } else { Ok(()) }
}

/// On Windows, an antivirus holds a new file for a moment, and nobody else can move it or remove it meanwhile.
fn retry(action: impl Fn() -> std::io::Result<()>) -> std::io::Result<()> {
    for _ in 0..if cfg!(windows) { 20 } else { 0 } {
        match action() {
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => std::thread::sleep(std::time::Duration::from_millis(150)),
            result => return result,
        }
    }
    action()
}

/// Whether this program is in a folder.
fn runs_in(folder: &Path) -> bool {
    let program = env::current_exe().and_then(|p| p.canonicalize());
    program.is_ok_and(|program| folder.canonicalize().is_ok_and(|folder| program.starts_with(folder)))
}

fn size(folder: &Path) -> u64 {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.map(|e| if e.path().is_dir() { size(&e.path()) } else { e.metadata().map_or(0, |m| m.len()) }).sum()
}

/// Year, month and day of a time, in the calendar of today.
fn day(time: SystemTime) -> String {
    let days = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86400) as i64 + 719_468;
    let (era, of_era) = (days / 146_097, days % 146_097);
    let year = (of_era - of_era / 1460 + of_era / 36524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let (day, month) = (of_year - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    format!("{:04}-{month:02}-{day:02}", year + era * 400 + i64::from(month <= 2))
}

/// The version that a program tells.
fn told(program: &Path) -> Answer<String> {
    let output = Command::new(program).arg("--version").output().map_err(at(program))?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let version = text.strip_prefix("fablecart ").filter(|v| is_version(v));
    version.map(str::to_owned).ok_or_else(|| format!("{} does not run on this computer", program.display()))
}

/// GitHub sends the archives from another address, always encrypted.
fn fetch(url: &str, file: &Path) -> Answer<()> {
    let get = || net::Web::new(url, 5).get(url, MAX_ARCHIVE, &AtomicBool::new(false), |_| {});
    // Once more when the connection was cut.
    let bytes = get().or_else(|why| if matches!(why, net::Failure::Silent(_)) { get() } else { Err(why) }).map_err(|why| format!("cannot download {url}: {why}"))?;
    fs::write(file, bytes).map_err(at(file))
}

/// What to say when this console was made for another processor. Windows translates it, but not in the process of a game, which has no right at all.
pub fn other_processor() -> Option<String> {
    let (own, here) = (env::consts::ARCH, system::processor());
    (own != here).then(|| format!("this console was made for the processor {own}, and this computer has another one, {here}: games cannot open in a window. Take the archive that ends with {}-{here}.tar.gz at {RELEASES}/latest, and run its setup: it replaces this one and keeps the saves. Until then, play --browser works", env::consts::OS))
}

/// Fingerprint, name and version of the archive for this computer, in the list of a release. Its processor may be another one than ours: Windows translates.
fn listed(sums: &str) -> Option<(&str, &str, &str)> {
    let end = format!("-{}-{}.tar.gz", env::consts::OS, system::processor());
    sums.lines().find_map(|line| {
        let (sum, name) = line.split_once("  ")?;
        let version = name.strip_prefix("fablecart-")?.strip_suffix(&end)?;
        is_version(version).then_some((sum, name, version))
    })
}

/// What an update found: a version to use, or the latest one when it is not newer.
enum Brought {
    Version(String),
    Nothing(String),
}

impl Home {
    pub fn find() -> Answer<Self> {
        let user = env::home_dir().filter(|h| !h.as_os_str().is_empty()).ok_or("the folder of the user is unknown: the console is installed there")?;
        Ok(Self::of(user))
    }

    fn of(user: PathBuf) -> Self {
        Self { root: system::root(&user), user }
    }

    /// What belongs to the player, which an update never touches.
    pub fn data(&self) -> PathBuf {
        self.root.join("data")
    }

    /// Programs of the games, ready for this processor: made again when they are missing.
    pub fn translated(&self) -> PathBuf {
        self.root.join("translated")
    }

    fn shown(&self, path: &Path) -> String {
        shown(path, Some(&self.user))
    }

    fn folder(&self, version: &str) -> PathBuf {
        self.root.join("versions").join(version)
    }

    fn program(&self) -> PathBuf {
        self.root.join("current").join(system::PROGRAM)
    }

    /// Installed versions, the oldest first.
    pub fn versions(&self) -> Vec<String> {
        let entries = fs::read_dir(self.root.join("versions")).into_iter().flatten().flatten();
        let mut list: Vec<String> = entries.filter_map(|e| e.file_name().into_string().ok()).filter(|v| is_version(v)).collect();
        list.sort_by(|a, b| compare(a, b));
        list
    }

    fn current(&self) -> Option<String> {
        fs::read_link(self.root.join("current")).ok()?.file_name()?.to_str().map(str::to_owned)
    }

    /// Puts a whole console in its place, after a trial. `ready` is on the same disk.
    fn receive(&self, ready: &Path) -> Answer<String> {
        let version = told(&ready.join(system::PROGRAM))?;
        let folder = self.folder(&version);
        fs::create_dir_all(self.root.join("versions")).map_err(at(&self.root))?;
        if cfg!(windows) && runs_in(&folder) {
            return Err(format!("{version} is running, and Windows does not let it be replaced: run setup from the decompressed archive"));
        }
        remove_folder(&folder)?;
        retry(|| fs::rename(ready, &folder)).map_err(at(&folder))?;
        // The files of an archive have no date: this one tells when it was installed.
        system::touch(&folder);
        Ok(version)
    }

    /// An empty folder for what is not ready yet.
    fn workshop(&self) -> Answer<PathBuf> {
        let folder = self.root.join(".new");
        remove_folder(&folder)?;
        fs::create_dir_all(&folder).map_err(at(&folder))?;
        Ok(folder)
    }

    /// What is installed, and what the user can still choose.
    fn state(&self) -> Value {
        let (program, next) = (self.shown(&self.program()), Vec::from_iter(self.next_step()));
        let mut state = json!({ "ok": true, "version": self.current(), "installed": self.versions(), "program": program, "command": self.has_command() && self.in_path(), "next": next });
        if let Some(why) = other_processor() {
            state["warning"] = json!(why);
        }
        state
    }

    /// From a decompressed archive: installs it. Afterwards, adds or removes the command.
    pub fn setup(&self, options: &[String]) -> Answer<Value> {
        if let Some(wrong) = options.iter().find(|o| !["--command", "--path", "--no-command"].contains(&o.as_str())) {
            return Err(format!("unknown option {wrong}: use --command, --path or --no-command"));
        }
        let asked = |name: &str| options.iter().any(|o| o == name);
        let program = env::current_exe().and_then(|p| real(&p)).map_err(|e| e.to_string())?;
        let folder = program.parent().unwrap_or(&program);
        let installed = real(&self.root).is_ok_and(|root| folder.starts_with(root));
        if !installed {
            if !folder.join("engine").is_dir() {
                return Err("this program comes from the repository: run tools/build_here.sh, which compiles and installs it".into());
            }
            let ready = self.workshop()?.join("fablecart");
            copy_tree(folder, &ready).map_err(at(&ready))?;
            let version = self.receive(&ready)?;
            remove_folder(&self.root.join(".new"))?;
            system::lead(&self.root, &version)?;
            self.prepare();
        }
        if asked("--no-command") {
            self.remove_command()?;
            return Ok(self.state());
        }
        let yes = |question: &str| options.is_empty() && ask(question).is_some_and(|a| ["y", "yes"].contains(&a.to_lowercase().as_str()));
        self.offer_command(asked("--command"), asked("--path"), &yes)?;
        Ok(self.state())
    }

    /// Without a target, the latest version. A target is a version, or an archive already here.
    pub fn update(&self, target: Option<&str>) -> Answer<Value> {
        let before = self.current().ok_or("the console is not installed: run setup from its archive first")?;
        let work = self.workshop()?;
        let found = self.bring(target, &before, &work);
        // Also after a failure: nothing must be left behind.
        remove_folder(&work)?;
        match found? {
            Brought::Version(version) => self.change(&version, &before),
            Brought::Nothing(latest) => Ok(json!({ "ok": true, "version": before, "note": format!("{latest} is the latest version: nothing to do") })),
        }
    }

    /// Finds the version to use, and puts it with the installed ones.
    fn bring(&self, target: Option<&str>, before: &str, work: &Path) -> Answer<Brought> {
        let version = if let Some(archive) = target.filter(|t| t.ends_with(".tar.gz")) {
            self.open(Path::new(archive), work)?
        } else {
            let base = env::var("FABLECART_RELEASES").unwrap_or_else(|_| RELEASES.into());
            let place = match target {
                Some(version) if is_version(version) => format!("{base}/download/v{version}"),
                Some(other) => return Err(format!("\"{other}\" is not a version such as {OWN}, nor an archive .tar.gz")),
                None => format!("{base}/latest/download"),
            };
            let sums = work.join("SHA256SUMS");
            fetch(&format!("{place}/SHA256SUMS"), &sums)?;
            let sums = fs::read_to_string(&sums).map_err(at(&sums))?;
            let (sum, name, version) = listed(&sums).ok_or("this release has nothing for this kind of computer")?;
            if target.is_none() && compare(version, before) != Ordering::Greater {
                return Ok(Brought::Nothing(version.to_owned()));
            }
            if !self.versions().iter().any(|v| v == version) {
                let archive = work.join("archive.tar.gz");
                // The version in the address, and not "latest", which may change meanwhile.
                fetch(&format!("{base}/download/v{version}/{name}"), &archive)?;
                let got = Sha256::digest(fs::read(&archive).map_err(at(&archive))?);
                if got.iter().map(|b| format!("{b:02x}")).collect::<String>() != sum {
                    return Err(format!("{name} is damaged: its fingerprint is not the one of the release. Nothing was changed"));
                }
                let found = self.open(&archive, work)?;
                if found != version {
                    return Err(format!("{name} holds the version {found}"));
                }
            }
            version.to_owned()
        };
        Ok(Brought::Version(version))
    }

    /// Decompresses an archive and puts it with the installed versions.
    fn open(&self, archive: &Path, work: &Path) -> Answer<String> {
        let output = Command::new(system::tool("tar")).arg("-xzf").arg(archive).arg("-C").arg(work).output().map_err(|e| format!("tar is needed: {e}"))?;
        if !output.status.success() {
            return Err(format!("{}: {}", archive.display(), String::from_utf8_lossy(&output.stderr).trim()));
        }
        self.receive(&work.join("fablecart"))
    }

    /// Goes back to an older version, or forward again.
    pub fn switch(&self, version: Option<&str>) -> Answer<Value> {
        let list = self.versions().join(", ");
        let version = version.filter(|v| self.versions().iter().any(|i| i == v)).ok_or(format!("choose one of the installed versions: {list}"))?;
        self.change(version, &self.current().unwrap_or_default())
    }

    /// The version in use knows what it needs, and an old one does not know this word: the first game is then longer to open.
    fn prepare(&self) {
        let _ = Command::new(self.program()).arg("prepare").output();
    }

    /// The games of this folder follow: each one receives the functions of the version and is tried again.
    fn change(&self, version: &str, before: &str) -> Answer<Value> {
        system::lead(&self.root, version)?;
        self.prepare();
        let folders = fs::read_dir("games").into_iter().flatten().flatten().map(|e| e.path()).chain([PathBuf::from(".")]);
        let mut folders: Vec<PathBuf> = folders.filter(|f| f.join("sdk").is_dir() && f.join("game").is_dir()).collect();
        folders.sort();
        let try_again = |folder: &PathBuf| {
            let output = Command::new(self.program()).arg("renew").current_dir(folder).output();
            let answer = output.ok().and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok());
            json!({ "game": slashes(folder), "answer": answer.unwrap_or_else(|| json!({ "ok": false, "error": "this version cannot try it again by itself" })) })
        };
        let games: Vec<Value> = folders.iter().map(try_again).collect();
        let good = games.iter().all(|g| g["answer"]["ok"] == true);
        let mut answer = json!({ "ok": true, "version": version, "before": before, "games": games });
        if version != before {
            answer["back"] = json!(format!("{} use {before}", self.shown(&self.program())));
        }
        if !good {
            answer["note"] = json!("the version was changed, but a game has a problem: tell the user, who can go back");
        }
        Ok(answer)
    }

    pub fn uninstall(&self, options: &[String]) -> Answer<Value> {
        let (flags, mut wanted): (Vec<String>, Vec<String>) = options.iter().cloned().partition(|o| o.starts_with("--"));
        if let Some(wrong) = flags.iter().find(|f| !["--all", "--data"].contains(&f.as_str())) {
            return Err(format!("unknown option {wrong}: use versions, or --all, and --data with it"));
        }
        let (versions, current) = (self.versions(), self.current().unwrap_or_default());
        let mut all = flags.iter().any(|f| f == "--all");
        let data = flags.iter().any(|f| f == "--data");
        if data && !all {
            return Err("--data removes what every game kept for its player: it only goes with --all".into());
        }
        if !all && wanted.is_empty() {
            let line = |v: &String| {
                let folder = self.folder(v);
                let date = fs::metadata(&folder).and_then(|m| m.modified()).map(day).unwrap_or_default();
                json!({ "version": v, "installed": date, "megabytes": size(&folder) / 1_000_000, "in_use": *v == current })
            };
            let list: Vec<Value> = versions.iter().map(line).collect();
            let table = list.iter().map(|v| format!("{}  {}  {} MB{}\n", v["version"].as_str().unwrap_or_default(), v["installed"].as_str().unwrap_or_default(), v["megabytes"], if v["in_use"] == true { "  in use" } else { "" }));
            let question = format!("{}Versions to remove, separated by spaces, or all:", table.collect::<String>());
            match ask(&question).filter(|a| !a.is_empty()) {
                Some(answer) if answer == "all" => all = true,
                Some(answer) => wanted = answer.split_whitespace().map(str::to_owned).collect(),
                None => {
                    let next = "nothing was removed: ask the user which versions to remove, then uninstall VERSION..., or uninstall --all. An old cartridge may need an old version";
                    return Ok(json!({ "ok": true, "installed": list, "next": next }));
                }
            }
        }
        if all {
            wanted = versions.clone();
        }
        if let Some(unknown) = wanted.iter().find(|v| !versions.contains(v)) {
            return Err(format!("{unknown} is not installed: {}", versions.join(", ")));
        }
        let left: Vec<&String> = versions.iter().filter(|v| !wanted.contains(v)).collect();
        if let (true, Some(other)) = (wanted.contains(&current), left.last()) {
            return Err(format!("{current} is in use: choose another version first, with {} use {other}", self.shown(&self.program())));
        }
        // Before the links: this program may have been found through them.
        for version in &wanted {
            system::leave(&self.folder(version), &self.root)?;
        }
        if left.is_empty() {
            // The links go first: nothing must lead to a console that is gone.
            self.remove_command()?;
            system::remove_link(&self.root.join("current"))?;
        }
        for version in &wanted {
            remove_folder(&self.folder(version))?;
        }
        let kept = self.data();
        if data {
            remove_folder(&kept)?;
        }
        if left.is_empty() {
            remove_folder(&self.translated())?;
            // Left by an update that was stopped.
            remove_folder(&self.root.join(".new"))?;
            for folder in [self.root.join("versions"), self.root.clone()] {
                // Refused by the system when something is still inside.
                let _ = fs::remove_dir(folder);
            }
        }
        let mut answer = json!({ "ok": true, "removed": wanted, "installed": left });
        if kept.exists() && left.is_empty() {
            answer["note"] = json!(format!("{} still has what the games kept for their player, and the key of the site", self.shown(&kept)));
        }
        Ok(answer)
    }

    /// Another installed version for a cartridge that this one cannot play, and what to type.
    pub fn other_player(&self, made: &str, cart: &str) -> Option<String> {
        let list = self.versions();
        let version = list.iter().filter(|v| *v != OWN).find(|v| compare(v, made) != Ordering::Less)?;
        let old = if compare(version, OWN) == Ordering::Less { ". Ask the player first: mistakes that make a received cartridge dangerous may have been corrected since" } else { "" };
        Some(format!("Fablecart {version} is installed: {} play {cart}{old}", self.shown(&self.folder(version).join(system::PROGRAM))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(name: &str, versions: &[&str]) -> Home {
        let home = Home::of(env::temp_dir().join(format!("fablecart-{name}-{}", std::process::id())));
        for version in versions {
            fs::create_dir_all(home.folder(version)).unwrap();
        }
        home
    }

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn versions_are_removed_and_the_one_in_use_goes_last() {
        let home = home("remove", &["0.10.0", "0.9.0", "0.2.0", "not-a-version"]);
        fs::create_dir_all(home.root.join("data")).unwrap();
        fs::create_dir_all(home.translated()).unwrap();
        system::lead(&home.root, "0.9.0").unwrap();
        system::lead(&home.root, "0.10.0").unwrap();
        assert_eq!((home.versions(), home.current().unwrap()), (words("0.2.0 0.9.0 0.10.0"), "0.10.0".into()));
        assert!(home.uninstall(&words("0.10.0")).unwrap_err().contains("use 0.9.0"));
        assert!(home.uninstall(&words("1.0.0")).unwrap_err().contains("not installed"));
        assert!(home.uninstall(&words("../data")).unwrap_err().contains("not installed"));
        assert!(home.uninstall(&words("0.2.0 --data")).unwrap_err().contains("--all"));
        assert_eq!(home.uninstall(&words("0.2.0")).unwrap()["installed"], json!(["0.9.0", "0.10.0"]));
        assert!(home.uninstall(&words("--all")).unwrap()["note"].as_str().unwrap().contains("data"));
        assert!(home.root.join("data").is_dir() && !home.translated().exists() && home.current().is_none() && home.versions().is_empty());
        fs::remove_dir_all(&home.user).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_command_of_someone_else_is_kept() {
        let home = home("command", &["0.1.0"]);
        system::lead(&home.root, "0.1.0").unwrap();
        fs::create_dir_all(home.link().parent().unwrap()).unwrap();
        fs::write(home.link(), "mine").unwrap();
        assert!(home.add_command().unwrap_err().contains("not ours"));
        home.remove_command().unwrap();
        assert_eq!(fs::read_to_string(home.link()).unwrap(), "mine");
        remove(&home.link()).unwrap();
        home.add_command().unwrap();
        assert!(home.has_command());
        home.remove_command().unwrap();
        assert!(!home.has_command());
        fs::remove_dir_all(&home.user).unwrap();
    }

    #[test]
    fn a_cartridge_finds_the_version_that_plays_it() {
        let home = home("other", &["0.0.1", "0.0.5", "9.0.0"]);
        assert!(home.other_player("0.0.1", "a.wasm").unwrap().contains(&format!("versions/0.0.1/{} play a.wasm. Ask the player", system::PROGRAM)));
        assert!(home.other_player("0.0.3", "a.wasm").unwrap().contains("versions/0.0.5/"));
        assert!(home.other_player("8.0.0", "a.wasm").unwrap().ends_with(&format!("versions/9.0.0/{} play a.wasm", system::PROGRAM)));
        assert_eq!(home.other_player("10.0.0", "a.wasm"), None);
        fs::remove_dir_all(&home.user).unwrap();
    }

    #[test]
    fn a_release_is_read() {
        let name = format!("fablecart-0.2.0-{}-{}.tar.gz", env::consts::OS, system::processor());
        assert_eq!(listed(&format!("aa  fablecart-0.2.0-other-cpu.tar.gz\nbb  {name}\n")), Some(("bb", name.as_str(), "0.2.0")));
        assert_eq!(listed("bb  fablecart-../../x-linux-x86_64.tar.gz"), None);
        assert_eq!([0, 951_782_400, 1_798_588_800].map(|s| day(UNIX_EPOCH + std::time::Duration::from_secs(s))), ["1970-01-01", "2000-02-29", "2026-12-30"]);
    }
}
