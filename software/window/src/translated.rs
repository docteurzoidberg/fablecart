//! Programs already translated for this processor, so that a game opens at once the next times. Every game in TypeScript holds the same
//! engine, the long part: one of them is enough for all.
//!
//! This is code that the processor runs as it is. Only the closed process of a game ever loads it, and what is written here was given by such
//! a process before the first instruction of its game.

use native::machine::Name;
use sha2::{Digest, Sha256};
use std::{fs, io, path::{Path, PathBuf}, time::SystemTime};

/// The oldest ones are forgotten above this.
const MOST: u64 = 200 << 20;
const SUM: usize = 32;

pub struct Translated {
    folder: PathBuf,
}

impl Translated {
    pub fn new(folder: &Path) -> Self {
        Self { folder: folder.to_owned() }
    }

    fn place(&self, name: &Name) -> PathBuf {
        self.folder.join(name.iter().map(|byte| format!("{byte:02x}")).collect::<String>() + ".code")
    }

    /// Nothing for a file that is damaged: the program is translated again.
    pub fn get(&self, name: &Name) -> Option<Vec<u8>> {
        let place = self.place(name);
        let mut file = fs::read(&place).ok()?;
        let code = file.split_off(SUM.min(file.len()));
        if file[..] != Sha256::digest(&code)[..] {
            return None;
        }
        // Used today: the last one to be forgotten.
        let _ = fs::File::options().append(true).open(place).and_then(|file| file.set_modified(SystemTime::now()));
        Some(code)
    }

    pub fn keep(&self, name: &Name, code: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let place = self.place(name);
        // Two games may open at the same time.
        let next = place.with_extension(std::process::id().to_string());
        fs::write(&next, [&Sha256::digest(code)[..], code].concat())?;
        fs::rename(next, place)?;
        self.forget(MOST)
    }

    /// Also takes away what a stopped window left half written.
    fn forget(&self, most: u64) -> io::Result<()> {
        let mut files: Vec<_> = fs::read_dir(&self.folder)?.flatten().filter_map(|entry| {
            let about = entry.metadata().ok()?;
            Some((about.modified().ok()?, about.len(), entry.path()))
        }).collect();
        files.sort_by(|a, b| b.cmp(a));
        let mut total = 0;
        for (_, size, path) in files {
            total += size;
            if total > most {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn what_is_kept_comes_back_whole_or_not_at_all() {
        let folder = std::env::temp_dir().join(format!("fablecart-translated-{}", std::process::id()));
        let kept = Translated::new(&folder);
        let names = [[1; 32], [2; 32], [3; 32]];
        assert_eq!(kept.get(&names[0]), None);
        for (age, name) in names.iter().enumerate() {
            kept.keep(name, &[age as u8; 100]).unwrap();
            let time = SystemTime::now() - Duration::from_secs(100 - age as u64);
            fs::File::options().append(true).open(kept.place(name)).unwrap().set_modified(time).unwrap();
        }
        // The first one was used just now: the second one is the oldest.
        assert_eq!(kept.get(&names[0]), Some(vec![0; 100]));
        kept.forget(300).unwrap();
        assert_eq!(names.map(|name| kept.get(&name).is_some()), [true, false, true]);
        for damage in [vec![], vec![7; 10], fs::read(kept.place(&names[0])).unwrap()[..131].to_vec()] {
            fs::write(kept.place(&names[0]), damage).unwrap();
            assert_eq!(kept.get(&names[0]), None);
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
