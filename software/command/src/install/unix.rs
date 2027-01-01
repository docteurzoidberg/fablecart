//! Linux and Mac: links, a command in ~/.local/bin, and the file that the shell reads when it opens.

use super::{Answer, Home, MARK, at, remove};
use std::{env, fs, io::Write, path::{Path, PathBuf}, time::SystemTime};

pub const PROGRAM: &str = "fablecart";

pub fn root(user: &Path) -> PathBuf {
    user.join(if cfg!(target_os = "macos") { "Library/Application Support/Fablecart" } else { ".local/share/fablecart" })
}

pub fn processor() -> &'static str {
    env::consts::ARCH
}

/// A program of the system.
pub fn tool(name: &str) -> PathBuf {
    name.into()
}

/// Makes `current` lead to a version, at once: a program that starts meanwhile finds one or the other.
pub fn lead(root: &Path, version: &str) -> Answer<()> {
    let link = root.join(".current");
    remove(&link)?;
    std::os::unix::fs::symlink(Path::new("versions").join(version), &link).map_err(at(&link))?;
    fs::rename(&link, root.join("current")).map_err(at(&root.join("current")))
}

pub fn remove_link(link: &Path) -> Answer<()> {
    remove(link)
}

/// Gives a folder the date of today.
pub fn touch(folder: &Path) {
    let _ = fs::File::open(folder).and_then(|f| f.set_modified(SystemTime::now()));
}

/// A program can be removed while it runs.
pub fn leave(_folder: &Path, _root: &Path) -> Answer<()> {
    Ok(())
}

impl Home {
    pub(super) fn link(&self) -> PathBuf {
        self.user.join(".local/bin/fablecart")
    }

    pub(super) fn has_command(&self) -> bool {
        fs::read_link(self.link()).is_ok_and(|to| to == self.program())
    }

    pub(super) fn in_path(&self) -> bool {
        env::var_os("PATH").is_some_and(|path| env::split_paths(&path).any(|folder| folder == self.user.join(".local/bin")))
    }

    /// File read by the shell of the user when a terminal opens, and the line that it needs.
    fn shell(&self) -> Option<(PathBuf, &'static str)> {
        let export = r#"export PATH="$HOME/.local/bin:$PATH""#;
        let shell = env::var("SHELL").ok()?;
        let (file, line) = match shell.rsplit('/').next()? {
            // The terminal of a Mac opens login shells, for which bash reads another file.
            "bash" if cfg!(target_os = "macos") => (".bash_profile", export),
            "bash" => (".bashrc", export),
            "zsh" => (".zshrc", export),
            "fish" => (".config/fish/config.fish", "fish_add_path ~/.local/bin"),
            _ => return None,
        };
        Some((self.user.join(file), line))
    }

    pub(super) fn add_command(&self) -> Answer<()> {
        let link = self.link();
        if self.has_command() {
            return Ok(());
        }
        if link.symlink_metadata().is_ok() {
            return Err(format!("{} already exists and is not ours: nothing was changed", self.shown(&link)));
        }
        let folder = link.parent().unwrap_or(&self.user);
        fs::create_dir_all(folder).map_err(at(folder))?;
        std::os::unix::fs::symlink(self.program(), &link).map_err(at(&link))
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

    /// Adds what was asked by an option, or accepted by a person.
    pub(super) fn offer_command(&self, command: bool, path: bool, yes: &dyn Fn(&str) -> bool) -> Answer<()> {
        if command || (!self.has_command() && yes("Type \"fablecart\" in your terminals? It adds a link in ~/.local/bin. [y/N]")) {
            self.add_command()?;
        }
        if path || (self.has_command() && !self.in_path() && self.shell().is_some_and(|(file, line)| yes(&format!("Add this line to {}? {line} [y/N]", self.shown(&file))))) {
            self.add_path()?;
        }
        Ok(())
    }

    /// Removes the command, and the line that we added.
    pub(super) fn remove_command(&self) -> Answer<()> {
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

    /// What the user can still choose about the command.
    pub(super) fn next_step(&self) -> Option<String> {
        let program = self.shown(&self.program());
        if !self.has_command() {
            return Some(format!("to type fablecart in a terminal: ask the user, then {program} setup --command. It only adds a link, {}", self.shown(&self.link())));
        }
        if self.in_path() {
            return None;
        }
        Some(match self.shell() {
            Some((file, _)) if fs::read_to_string(&file).is_ok_and(|t| t.contains(MARK)) => "open a new terminal: this one does not know the command yet".into(),
            Some((file, line)) => format!("~/.local/bin is not in the PATH: ask the user, then {program} setup --path. It adds this line to {}: {line}", self.shown(&file)),
            None => "~/.local/bin is not in the PATH of this shell: the user must add it by hand".into(),
        })
    }
}
