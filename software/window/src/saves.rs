//! Where the save of each game is, beside those of the other games.

use std::{fs, io, path::{Path, PathBuf}};

/// The id of a game belongs to it, whatever the name of its file. It comes from the game: only plain characters.
pub fn place(folder: &Path, id: &str, cart: &Path) -> PathBuf {
    let safe = !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    let name = if safe { id.to_owned() } else { cart.file_stem().unwrap_or_default().to_string_lossy().into_owned() };
    folder.join(format!("{name}.save"))
}

/// Never leaves half a save behind.
pub fn keep(place: &Path, save: &[u8]) -> io::Result<()> {
    fs::create_dir_all(place.parent().unwrap_or(Path::new(".")))?;
    let next = place.with_extension("new");
    fs::write(&next, save)?;
    fs::rename(next, place)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_cannot_choose_a_file_elsewhere() {
        let folder = Path::new("saves");
        assert_eq!(place(folder, "ab-1_c", Path::new("x/Game.wasm")), folder.join("ab-1_c.save"));
        for id in ["", "../x", "a/b", "a.b", &"a".repeat(65)] {
            assert_eq!(place(folder, id, Path::new("x/Game.wasm")), folder.join("Game.save"));
        }
    }
}
