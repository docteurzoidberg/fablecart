//! The states of each game: everything needed to go on from one moment, with its picture. One folder for each game.

use crate::{saves, screen::Screen, words};
use console_core::{WIDTH, shell::{COVER_HEIGHT, COVER_WIDTH, Cover, SLOT_COLORS, SLOTS, Slot}, state};
use std::{fs, io, path::{Path, PathBuf}, time::UNIX_EPOCH};

const MAGIC: &[u8; 4] = b"FCW1";
/// The picture, before the state: red, green and blue of each pixel, half the size of the screen.
const PICTURE: usize = COVER_WIDTH * COVER_HEIGHT * 3;

pub struct States {
    folder: PathBuf,
    /// A state only goes on in the cartridge that made it.
    cart: u64,
}

impl States {
    pub fn new(folder: &Path, id: &str, file: &Path, cart: &[u8]) -> Self {
        Self { folder: saves::place(folder, id, file).with_extension(""), cart: state::cart_id(cart) }
    }

    fn place(&self, slot: usize) -> PathBuf {
        self.folder.join(if slot == 0 { "auto.state".into() } else { format!("{slot}.state") })
    }

    /// `rgba` is the picture of the game.
    pub fn write(&self, slot: usize, rgba: &[u8], state: &[u8]) -> io::Result<()> {
        let pixel = |x: usize, y: usize, channel: usize| u32::from(rgba[(y * WIDTH + x) * 4 + channel]);
        let picture = (0..PICTURE).map(|index| {
            let (x, y, c) = (index / 3 % COVER_WIDTH * 2, index / 3 / COVER_WIDTH * 2, index % 3);
            ((pixel(x, y, c) + pixel(x + 1, y, c) + pixel(x, y + 1, c) + pixel(x + 1, y + 1, c) + 2) / 4) as u8
        });
        let file: Vec<u8> = MAGIC.iter().copied().chain(picture).chain(state.iter().copied()).collect();
        saves::keep(&self.place(slot), &file)
    }

    /// The picture and the state.
    fn read(&self, slot: usize) -> Option<(Vec<u8>, Vec<u8>)> {
        let file = fs::read(self.place(slot)).ok()?;
        let (picture, state) = file.strip_prefix(MAGIC)?.split_at_checked(PICTURE)?;
        Some((picture.to_vec(), state.to_vec()))
    }

    pub fn state(&self, slot: usize) -> Option<Vec<u8>> {
        self.read(slot).map(|(_, state)| state)
    }

    /// What the menu shows of this place.
    pub fn slot(&self, slot: usize, screen: &Screen) -> Slot {
        let Some((picture, state)) = self.read(slot) else { return Slot::default() };
        let time = fs::metadata(self.place(slot)).and_then(|about| about.modified()).ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |time| time.as_secs());
        Slot { picture: Some(Cover::reduce(picture.as_chunks::<3>().0, SLOT_COLORS)), date: words::moment(screen, time), time, old: !state::belongs(self.cart, &state) }
    }

    pub fn slots(&self, screen: &Screen) -> Vec<Slot> {
        (0..SLOTS).map(|slot| self.slot(slot, screen)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use console_core::HEIGHT;

    #[test]
    fn a_state_comes_back_with_its_picture() {
        let folder = std::env::temp_dir().join(format!("fablecart-states-{}", std::process::id()));
        let states = States::new(&folder, "../x", Path::new("a/Game.wasm"), b"cart");
        assert_eq!(states.folder, folder.join("Game"));
        states.write(2, &[7; WIDTH * HEIGHT * 4], b"state").unwrap();
        assert_eq!(states.read(2), Some((vec![7; PICTURE], b"state".to_vec())));
        assert_eq!(states.state(1), None);
        for damaged in [&b""[..], b"FCW1", &[0; 60_000]] {
            fs::write(states.place(3), damaged).unwrap();
            assert_eq!(states.state(3), None);
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
