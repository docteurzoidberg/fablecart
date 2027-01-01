//! Windows: a junction, which needs no administrator rights, and the PATH of the account, in the registry.

use super::{Answer, Home, at, retry};
use std::{env, fs, os::windows::fs::OpenOptionsExt, path::{Path, PathBuf}, time::SystemTime};
use windows_sys::Win32::{System::{SystemInformation::IMAGE_FILE_MACHINE_ARM64, Threading::{GetCurrentProcess, IsWow64Process2}}, UI::WindowsAndMessaging::{HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE}};
use winreg::{RegKey, RegValue, enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_EXPAND_SZ, RegType}};

pub const PROGRAM: &str = "fablecart.exe";

pub fn root(user: &Path) -> PathBuf {
    user.join("AppData").join("Local").join("Fablecart")
}

/// The one of this computer, also when Windows translates our program for it.
pub fn processor() -> &'static str {
    let (mut program, mut computer) = (0, 0);
    // SAFETY: a question about this process.
    let known = unsafe { IsWow64Process2(GetCurrentProcess(), &mut program, &mut computer) } != 0;
    if known && computer == IMAGE_FILE_MACHINE_ARM64 { "aarch64" } else { env::consts::ARCH }
}

/// A program of the system, and not another one with the same name: the tar of Git takes the C of a path for a computer.
pub fn tool(name: &str) -> PathBuf {
    let system = env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    system.join("System32").join(format!("{name}.exe"))
}

/// Makes `current` lead to a version. A junction cannot be replaced at once: for a moment, there is none.
pub fn lead(root: &Path, version: &str) -> Answer<()> {
    let link = root.join("current");
    remove_link(&link)?;
    junction::create(root.join("versions").join(version), &link).map_err(at(&link))
}

pub fn remove_link(link: &Path) -> Answer<()> {
    // Removes the junction only, never what it leads to.
    if link.symlink_metadata().is_ok() { retry(|| fs::remove_dir(link)).map_err(at(link)) } else { Ok(()) }
}

/// Gives a folder the date of today.
pub fn touch(folder: &Path) {
    const FILE_WRITE_ATTRIBUTES: u32 = 0x100;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    let file = fs::OpenOptions::new().access_mode(FILE_WRITE_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(folder);
    let _ = file.and_then(|f| f.set_modified(SystemTime::now()));
}

/// Windows refuses to remove a program that runs: this one goes to the temporary folder, and disappears when it ends. When that folder is on another
/// disk, it goes beside ours: never inside, or the folder of the console could not be removed.
pub fn leave(folder: &Path, root: &Path) -> Answer<()> {
    if super::runs_in(folder) { self_replace::self_delete_outside_path(root).map_err(at(folder)) } else { Ok(()) }
}

fn same(first: &str, second: &str) -> bool {
    first.trim_end_matches('\\').eq_ignore_ascii_case(second.trim_end_matches('\\'))
}

/// A list of folders with one more, or without it. The rest stays as it was written, a last semicolon included.
fn with(list: &str, folder: &str) -> String {
    if list.split(';').any(|f| same(f, folder)) {
        list.to_owned()
    } else if list.is_empty() {
        folder.to_owned()
    } else if list.ends_with(';') {
        format!("{list}{folder};")
    } else {
        format!("{list};{folder}")
    }
}

fn without(list: &str, folder: &str) -> String {
    list.split(';').filter(|f| !same(f, folder)).collect::<Vec<_>>().join(";")
}

/// The PATH of the account, as it is written: names such as %USERPROFILE% stay names.
fn read_path() -> Answer<(RegKey, String, RegType)> {
    let error = |e: std::io::Error| format!("the PATH of the account: {e}");
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE).map_err(error)?;
    match key.get_raw_value("Path") {
        Ok(value) => {
            let list = key.get_value::<String, _>("Path").map_err(error)?;
            Ok((key, list, value.vtype))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((key, String::new(), REG_EXPAND_SZ)),
        Err(e) => Err(error(e)),
    }
}

fn change_path(change: impl Fn(&str) -> String) -> Answer<()> {
    let (key, before, kind) = read_path()?;
    let after = change(&before);
    if after == before {
        return Ok(());
    }
    let bytes: Vec<u8> = after.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    key.set_raw_value("Path", &RegValue { bytes: bytes.into(), vtype: kind }).map_err(|e| format!("the PATH of the account: {e}"))?;
    // Tells the programs already open, so that the next terminal knows it.
    let name: Vec<u16> = "Environment\0".encode_utf16().collect();
    // SAFETY: the text ends with a zero, and lives until the end of the call.
    unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, name.as_ptr() as isize, SMTO_ABORTIFHUNG, 1000, std::ptr::null_mut()) };
    Ok(())
}

impl Home {
    /// The only thing in the folder of a version that can be typed is the program.
    fn command_folder(&self) -> String {
        self.root.join("current").to_string_lossy().into_owned()
    }

    pub(super) fn has_command(&self) -> bool {
        read_path().is_ok_and(|(_, list, _)| list.split(';').any(|f| same(f, &self.command_folder())))
    }

    pub(super) fn in_path(&self) -> bool {
        env::var("PATH").is_ok_and(|list| list.split(';').any(|f| same(f, &self.command_folder())))
    }

    /// One question only: the command and the PATH are the same thing here.
    pub(super) fn offer_command(&self, command: bool, path: bool, yes: &dyn Fn(&str) -> bool) -> Answer<()> {
        if command || path || (!self.has_command() && yes(&format!("Type \"fablecart\" in your terminals? It adds {} to the PATH of your account. [y/N]", self.command_folder()))) {
            change_path(|list| with(list, &self.command_folder()))?;
        }
        Ok(())
    }

    pub(super) fn remove_command(&self) -> Answer<()> {
        if self.has_command() { change_path(|list| without(list, &self.command_folder())) } else { Ok(()) }
    }

    /// What the user can still choose about the command.
    pub(super) fn next_step(&self) -> Option<String> {
        if !self.has_command() {
            return Some(format!("to type fablecart in a terminal: ask the user, then {} setup --command. It only adds {} to the PATH of the account", self.shown(&self.program()), self.shown(&self.root.join("current"))));
        }
        (!self.in_path()).then(|| "open a new terminal: this one does not know the command yet".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_keeps_everything_else() {
        let ours = r"C:\Users\me\AppData\Local\Fablecart\current";
        for before in ["", r"%USERPROFILE%\bin", r"C:\a;;C:\b;"] {
            let after = with(before, ours);
            assert!(after.starts_with(before) && after.trim_end_matches(';').ends_with(ours));
            assert_eq!(with(&after, ours), after);
            assert_eq!(without(&after, ours), before);
        }
        assert_eq!(without(&format!(r"C:\a;{}\;C:\b", ours.to_uppercase()), ours), r"C:\a;C:\b");
    }
}
