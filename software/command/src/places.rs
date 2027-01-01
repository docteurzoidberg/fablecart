//! Where the files of the console are: beside this program in an archive, or in the repository where they were built.

use std::path::{Path, PathBuf};

pub struct Places {
    /// Makes the cartridges.
    pub cart: PathBuf,
    /// Plays a game without a browser. Not on every system yet.
    pub window: PathBuf,
    pub tsc: PathBuf,
    /// The script engine inside the games in TypeScript, and the program that hides their source.
    pub runtime: PathBuf,
    pub compiler: PathBuf,
    /// The folder of cart-sdk.d.ts.
    pub sdk: PathBuf,
    pub rust_sdk: PathBuf,
    pub rust_voxel: PathBuf,
    /// The reference sheets of the console, in English.
    pub sheets: PathBuf,
    pub libraries: PathBuf,
    pub templates: PathBuf,
    /// The page that plays a game, and the core that it loads.
    pub page: PathBuf,
    pub core: PathBuf,
}

impl Places {
    /// The same folders for every system: tools/build_archive.py fills them.
    fn archive(root: &Path) -> Self {
        let tool = |name: &str| root.join("tools").join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        Self {
            cart: tool("cart"),
            window: root.join(format!("fablecart-window{}", std::env::consts::EXE_SUFFIX)),
            tsc: root.join("tools/typescript/lib").join(format!("tsc{}", std::env::consts::EXE_SUFFIX)),
            runtime: root.join("engine/runtime.wasm"),
            compiler: root.join("engine/compiler.wasm"),
            sdk: root.join("sdk/typescript"),
            rust_sdk: root.join("sdk/rust/lib.rs"),
            rust_voxel: root.join("sdk/rust/voxel.rs"),
            sheets: root.join("sdk/docs"),
            libraries: root.join("libraries"),
            templates: root.join("templates"),
            page: root.join("player"),
            core: root.join("player/console_core.wasm"),
        }
    }

    /// `software` is the folder of the repository.
    fn repository(software: &Path) -> Self {
        let typescript = software.join("languages/typescript");
        Self {
            cart: software.join("target/release/cart"),
            window: software.join("target/release/fablecart-window"),
            tsc: typescript.join("vendor/typescript/lib/tsc"),
            runtime: software.join("build/engine/runtime.wasm"),
            compiler: software.join("build/engine/compiler.wasm"),
            sdk: typescript.join("sdk"),
            rust_sdk: software.join("languages/rust/src/lib.rs"),
            rust_voxel: software.join("libraries/voxel/rust/voxel.rs"),
            sheets: software.join("../docs/spec"),
            libraries: software.join("build/libraries"),
            templates: software.join("command/templates"),
            page: software.join("web"),
            core: software.join("build/console_core.wasm"),
        }
    }

    /// No path is known when this program is compiled: it would tell the folders of whoever built it, and stop working when it moves.
    pub fn find() -> Result<Self, String> {
        // A link to this program, in a folder of commands, leads to the real one.
        let program = std::env::current_exe().and_then(|p| real(&p)).map_err(|e| format!("cannot find where the console is: {e}"))?;
        Self::around(&program)
    }

    fn around(program: &Path) -> Result<Self, String> {
        let folder = program.parent().unwrap_or(program);
        if folder.join("engine").is_dir() {
            return Ok(Self::archive(folder));
        }
        let software = program.ancestors().find(|f| f.join("command/templates").is_dir());
        software.map(Self::repository).ok_or_else(|| format!("the files of the console are not beside {}: keep its folder whole, or decompress the archive again", program.display()))
    }
}

/// The real place of a file, without the start that Windows gives to it, and that other programs do not understand.
pub fn real(path: &Path) -> std::io::Result<PathBuf> {
    let path = path.canonicalize()?;
    let plain = path.to_str().and_then(|p| p.strip_prefix(r"\\?\")).filter(|p| p.as_bytes().get(1) == Some(&b':'));
    Ok(plain.map_or_else(|| path.clone(), PathBuf::from))
}

/// A path of the game for a report: the same on every system, and it can be typed as it is.
pub fn slashes(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) { text.replace('\\', "/") } else { text.into_owned() }
}

/// What to type to call this program. It goes in the guide of a game, whose folder can be shared: the name of the user is left out,
/// and so is the version when `current` leads to the one in use.
pub fn typed() -> String {
    let program = std::env::current_exe().and_then(|p| real(&p)).unwrap_or_else(|_| "fablecart".into());
    let home = std::env::home_dir().and_then(|h| real(&h).ok());
    typed_from(&program, home.as_deref())
}

fn typed_from(program: &Path, home: Option<&Path>) -> String {
    let versions = program.ancestors().nth(2).filter(|f| f.ends_with("versions"));
    let current = versions.and_then(Path::parent).zip(program.file_name()).map(|(root, name)| root.join("current").join(name));
    shown(&current.filter(|p| p.exists()).unwrap_or_else(|| program.to_owned()), home)
}

/// A path as it can be typed in a terminal, without the name of the user.
pub fn shown(program: &Path, home: Option<&Path>) -> String {
    let (start, rest) = match home.and_then(|h| program.strip_prefix(h).ok()) {
        Some(rest) => ("~/", rest),
        None => ("", program),
    };
    // PowerShell and the shell of Git both take this form on Windows.
    let rest = slashes(rest);
    let plain = rest.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c) || (cfg!(windows) && c == ':'));
    if plain { format!("{start}{rest}") } else { format!("{start}'{}'", rest.replace('\'', r"'\''")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_are_beside_the_program_or_in_the_repository() {
        let root = std::env::temp_dir().join(format!("fablecart-places-{}", std::process::id()));
        let (archive, built) = (root.join("fablecart"), root.join("software/target/release"));
        for folder in [archive.join("engine"), built.clone(), root.join("software/command/templates"), root.join("alone")] {
            std::fs::create_dir_all(folder).unwrap();
        }
        assert_eq!(Places::around(&archive.join("fablecart")).unwrap().runtime, archive.join("engine/runtime.wasm"));
        assert_eq!(Places::around(&built.join("fablecart")).unwrap().page, root.join("software/web"));
        assert!(Places::around(&root.join("alone/fablecart")).is_err_and(|e| e.contains("decompress the archive again")));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_guide_of_a_game_tells_no_user_and_no_version() {
        let home = std::env::temp_dir().join(format!("fablecart-home-{}", std::process::id()));
        let program = home.join("share/versions/0.1.0/fablecart");
        assert_eq!(typed_from(&program, Some(&home)), "~/share/versions/0.1.0/fablecart");
        std::fs::create_dir_all(home.join("share/current")).unwrap();
        std::fs::write(home.join("share/current/fablecart"), "").unwrap();
        assert_eq!(typed_from(&program, Some(&home)), "~/share/current/fablecart");
        std::fs::remove_dir_all(&home).unwrap();
        assert_eq!(typed_from(Path::new("/opt/my tools/fablecart"), Some(&home)), "'/opt/my tools/fablecart'");
    }
}
