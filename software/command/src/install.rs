//! Installs the console for one user, without administrator rights: each version in its own folder, and `current` leads to the one in use.
//! What the games keep for their player is in `data`, which only `uninstall --all --data` removes.

use crate::{copy_tree, places::shown, version::{OWN, compare, is_version}};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{cmp::Ordering, env, fs, io::{IsTerminal, Write}, path::{Path, PathBuf}, process::Command, time::{SystemTime, UNIX_EPOCH}};

const RELEASES: &str = "https://github.com/docteurzoidberg/fablecart/releases";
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
fn ask(question: &str) -> Option<String> {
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
fn remove(file: &Path) -> Answer<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(at(file)(error)),
        _ => Ok(()),
    }
}

fn remove_folder(folder: &Path) -> Answer<()> {
    if folder.exists() { fs::remove_dir_all(folder).map_err(at(folder)) } else { Ok(()) }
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

/// With a program of the system: every one has curl or wget, which know its certificates.
fn fetch(url: &str, file: &Path) -> Answer<()> {
    let safe: &[&str] = if url.starts_with("https:") { &["--proto-redir", "=https"] } else { &[] };
    let mut curl = Command::new("curl");
    curl.args(["-fsSL", "--retry", "2"]).args(safe).arg("-o").arg(file).arg(url);
    let mut wget = Command::new("wget");
    wget.args(["-q", "-O"]).arg(file).arg(url);
    for command in [&mut curl, &mut wget] {
        match command.output() {
            Ok(output) if output.status.success() => return Ok(()),
            Ok(output) => return Err(format!("cannot download {url}: {}", String::from_utf8_lossy(&output.stderr).trim())),
            Err(_) => {}
        }
    }
    Err("curl or wget is needed to download the console".into())
}

/// Fingerprint, name and version of the archive for this kind of computer, in the list of a release.
fn listed(sums: &str) -> Option<(&str, &str, &str)> {
    let end = format!("-{}-{}.tar.gz", env::consts::OS, env::consts::ARCH);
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
        if !cfg!(target_os = "linux") {
            return Err("the console can only be installed on Linux for now".into());
        }
        let user = env::var_os("HOME").filter(|h| !h.is_empty()).ok_or("HOME is not set: the console is installed in the folder of the user")?;
        Ok(Self::of(user.into()))
    }

    fn of(user: PathBuf) -> Self {
        Self { root: user.join(".local/share/fablecart"), user }
    }

    fn shown(&self, path: &Path) -> String {
        shown(path, Some(&self.user))
    }

    fn folder(&self, version: &str) -> PathBuf {
        self.root.join("versions").join(version)
    }

    fn program(&self) -> PathBuf {
        self.root.join("current/fablecart")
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

    /// Changes the version in use, at once: a program that starts meanwhile finds one or the other.
    fn lead_to(&self, version: &str) -> Answer<()> {
        let link = self.root.join(".current");
        remove(&link)?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(Path::new("versions").join(version), &link).map_err(at(&link))?;
        fs::rename(&link, self.root.join("current")).map_err(at(&self.root.join("current")))
    }

    /// Puts a whole console in its place, after a trial. `ready` is on the same disk.
    fn receive(&self, ready: &Path) -> Answer<String> {
        let version = told(&ready.join("fablecart"))?;
        let folder = self.folder(&version);
        fs::create_dir_all(self.root.join("versions")).map_err(at(&self.root))?;
        remove_folder(&folder)?;
        fs::rename(ready, &folder).map_err(at(&folder))?;
        // The files of an archive have no date: this one tells when it was installed.
        let _ = fs::File::open(&folder).and_then(|f| f.set_modified(SystemTime::now()));
        Ok(version)
    }

    /// An empty folder for what is not ready yet.
    fn workshop(&self) -> Answer<PathBuf> {
        let folder = self.root.join(".new");
        remove_folder(&folder)?;
        fs::create_dir_all(&folder).map_err(at(&folder))?;
        Ok(folder)
    }

    fn link(&self) -> PathBuf {
        self.user.join(".local/bin/fablecart")
    }

    fn has_command(&self) -> bool {
        fs::read_link(self.link()).is_ok_and(|to| to == self.program())
    }

    fn in_path(&self) -> bool {
        env::var_os("PATH").is_some_and(|path| env::split_paths(&path).any(|folder| folder == self.user.join(".local/bin")))
    }

    /// File read by the shell of the user when a terminal opens, and the line that it needs.
    fn shell(&self) -> Option<(PathBuf, &'static str)> {
        let export = r#"export PATH="$HOME/.local/bin:$PATH""#;
        let shell = env::var("SHELL").ok()?;
        let (file, line) = match shell.rsplit('/').next()? {
            "bash" => (".bashrc", export),
            "zsh" => (".zshrc", export),
            "fish" => (".config/fish/config.fish", "fish_add_path ~/.local/bin"),
            _ => return None,
        };
        Some((self.user.join(file), line))
    }

    fn add_command(&self) -> Answer<()> {
        let link = self.link();
        if self.has_command() {
            return Ok(());
        }
        if link.symlink_metadata().is_ok() {
            return Err(format!("{} already exists and is not ours: nothing was changed", self.shown(&link)));
        }
        let folder = link.parent().unwrap_or(&self.user);
        fs::create_dir_all(folder).map_err(at(folder))?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(self.program(), &link).map_err(at(&link))?;
        Ok(())
    }

    /// Adds the folder of the command to the configuration of the shell.
    fn add_path(&self) -> Answer<()> {
        let (file, line) = self.shell().ok_or("this shell is unknown: add ~/.local/bin to its PATH by hand")?;
        let before = if file.exists() { fs::read_to_string(&file).map_err(at(&file))? } else { String::new() };
        if before.contains(MARK) {
            return Ok(());
        }
        let start = if before.is_empty() || before.ends_with('\n') { "" } else { "\n" };
        let write = fs::OpenOptions::new().append(true).create(true).open(&file).and_then(|mut f| write!(f, "{start}{MARK}\n{line}\n"));
        write.map_err(|e| format!("{e}. Add this line by hand to {}: {line}", self.shown(&file)))
    }

    /// Removes the command, and the line that we added.
    fn remove_command(&self) -> Answer<()> {
        if self.has_command() {
            remove(&self.link())?;
        }
        let Some((file, line)) = self.shell() else { return Ok(()) };
        let Ok(text) = fs::read_to_string(&file) else { return Ok(()) };
        let ours = format!("{MARK}\n{line}\n");
        if text.contains(&ours) {
            fs::write(&file, text.replace(&ours, "")).map_err(at(&file))?;
        }
        Ok(())
    }

    /// What is installed, and what the user can still choose.
    fn state(&self) -> Value {
        let program = self.shown(&self.program());
        let mut next = Vec::new();
        if !self.has_command() {
            next.push(format!("to type fablecart in a terminal: ask the user, then {program} setup --command. It only adds a link, {}", self.shown(&self.link())));
        } else if !self.in_path() {
            next.push(match self.shell() {
                Some((file, _)) if fs::read_to_string(&file).is_ok_and(|t| t.contains(MARK)) => "open a new terminal: this one does not know the command yet".into(),
                Some((file, line)) => format!("~/.local/bin is not in the PATH: ask the user, then {program} setup --path. It adds this line to {}: {line}", self.shown(&file)),
                None => "~/.local/bin is not in the PATH of this shell: the user must add it by hand".into(),
            });
        }
        json!({ "ok": true, "version": self.current(), "installed": self.versions(), "program": program, "command": self.has_command() && self.in_path(), "next": next })
    }

    /// From a decompressed archive: installs it. Afterwards, adds or removes the command.
    pub fn setup(&self, options: &[String]) -> Answer<Value> {
        if let Some(wrong) = options.iter().find(|o| !["--command", "--path", "--no-command"].contains(&o.as_str())) {
            return Err(format!("unknown option {wrong}: use --command, --path or --no-command"));
        }
        let asked = |name: &str| options.iter().any(|o| o == name);
        let program = env::current_exe().and_then(|p| p.canonicalize()).map_err(|e| e.to_string())?;
        let folder = program.parent().unwrap_or(&program);
        let installed = self.root.canonicalize().is_ok_and(|root| folder.starts_with(root));
        if !installed {
            if !folder.join("engine").is_dir() {
                return Err("this program comes from the repository: make an archive with tools/build_archive.py, decompress it, and run setup there".into());
            }
            let ready = self.workshop()?.join("fablecart");
            copy_tree(folder, &ready).map_err(at(&ready))?;
            let version = self.receive(&ready)?;
            remove_folder(&self.root.join(".new"))?;
            self.lead_to(&version)?;
        }
        if asked("--no-command") {
            self.remove_command()?;
            return Ok(self.state());
        }
        let yes = |question: &str| options.is_empty() && ask(question).is_some_and(|a| ["y", "yes"].contains(&a.to_lowercase().as_str()));
        if asked("--command") || (!self.has_command() && yes("Type \"fablecart\" in your terminals? It adds a link in ~/.local/bin. [y/N]")) {
            self.add_command()?;
        }
        if asked("--path") || (self.has_command() && !self.in_path() && self.shell().is_some_and(|(file, line)| yes(&format!("Add this line to {}? {line} [y/N]", self.shown(&file))))) {
            self.add_path()?;
        }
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
        let output = Command::new("tar").arg("-xzf").arg(archive).arg("-C").arg(work).output().map_err(|e| format!("tar is needed: {e}"))?;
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

    /// The games of this folder follow: each one receives the functions of the version and is tried again.
    fn change(&self, version: &str, before: &str) -> Answer<Value> {
        self.lead_to(version)?;
        let folders = fs::read_dir("games").into_iter().flatten().flatten().map(|e| e.path()).chain([PathBuf::from(".")]);
        let mut folders: Vec<PathBuf> = folders.filter(|f| f.join("sdk").is_dir() && f.join("game").is_dir()).collect();
        folders.sort();
        let try_again = |folder: &PathBuf| {
            let output = Command::new(self.program()).arg("renew").current_dir(folder).output();
            let answer = output.ok().and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok());
            json!({ "game": folder, "answer": answer.unwrap_or_else(|| json!({ "ok": false, "error": "this version cannot try it again by itself" })) })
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
        if left.is_empty() {
            // The links go first: nothing must lead to a console that is gone.
            self.remove_command()?;
            remove(&self.root.join("current"))?;
        }
        for version in &wanted {
            remove_folder(&self.folder(version))?;
        }
        let kept = self.root.join("data");
        if data {
            remove_folder(&kept)?;
        }
        if left.is_empty() {
            // Left by an update that was stopped.
            remove_folder(&self.root.join(".new"))?;
            for folder in [self.root.join("versions"), self.root.clone()] {
                // Refused by the system when something is still inside.
                let _ = fs::remove_dir(folder);
            }
        }
        let mut answer = json!({ "ok": true, "removed": wanted, "installed": left });
        if kept.exists() && left.is_empty() {
            answer["note"] = json!(format!("{} still has what the games kept for their player", self.shown(&kept)));
        }
        Ok(answer)
    }

    /// Another installed version for a cartridge that this one cannot play, and what to type.
    pub fn other_player(&self, made: &str, cart: &str) -> Option<String> {
        let list = self.versions();
        let version = list.iter().filter(|v| *v != OWN).find(|v| compare(v, made) != Ordering::Less)?;
        let old = if compare(version, OWN) == Ordering::Less { ". Ask the player first: mistakes that make a received cartridge dangerous may have been corrected since" } else { "" };
        Some(format!("Fablecart {version} is installed: {} play {cart}{old}", self.shown(&self.folder(version).join("fablecart"))))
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
        home.lead_to("0.9.0").unwrap();
        home.lead_to("0.10.0").unwrap();
        assert_eq!((home.versions(), home.current().unwrap()), (words("0.2.0 0.9.0 0.10.0"), "0.10.0".into()));
        assert!(home.uninstall(&words("0.10.0")).unwrap_err().contains("use 0.9.0"));
        assert!(home.uninstall(&words("1.0.0")).unwrap_err().contains("not installed"));
        assert!(home.uninstall(&words("../data")).unwrap_err().contains("not installed"));
        assert!(home.uninstall(&words("0.2.0 --data")).unwrap_err().contains("--all"));
        assert_eq!(home.uninstall(&words("0.2.0")).unwrap()["installed"], json!(["0.9.0", "0.10.0"]));
        assert!(home.uninstall(&words("--all")).unwrap()["note"].as_str().unwrap().contains("data"));
        assert!(home.root.join("data").is_dir() && home.current().is_none() && home.versions().is_empty());
        fs::remove_dir_all(&home.user).unwrap();
    }

    #[test]
    fn a_command_of_someone_else_is_kept() {
        let home = home("command", &["0.1.0"]);
        home.lead_to("0.1.0").unwrap();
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
        assert!(home.other_player("0.0.1", "a.wasm").unwrap().contains("versions/0.0.1/fablecart play a.wasm. Ask the player"));
        assert!(home.other_player("0.0.3", "a.wasm").unwrap().contains("versions/0.0.5/"));
        assert!(home.other_player("8.0.0", "a.wasm").unwrap().ends_with("versions/9.0.0/fablecart play a.wasm"));
        assert_eq!(home.other_player("10.0.0", "a.wasm"), None);
        fs::remove_dir_all(&home.user).unwrap();
    }

    #[test]
    fn a_release_is_read() {
        let name = format!("fablecart-0.2.0-{}-{}.tar.gz", env::consts::OS, env::consts::ARCH);
        assert_eq!(listed(&format!("aa  fablecart-0.2.0-other-cpu.tar.gz\nbb  {name}\n")), Some(("bb", name.as_str(), "0.2.0")));
        assert_eq!(listed("bb  fablecart-../../x-linux-x86_64.tar.gz"), None);
        assert_eq!([0, 951_782_400, 1_798_588_800].map(|s| day(UNIX_EPOCH + std::time::Duration::from_secs(s))), ["1970-01-01", "2000-02-29", "2026-12-30"]);
    }
}
