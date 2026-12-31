//! Save states: everything needed to continue a game, in one portable file.
//! A state saved by one host loads in the other.

use std::sync::Arc;

use crate::{Console, sprites_text::Files};

const MAGIC: &[u8; 4] = b"FCS5";
/// Memory is stored by pages of this size, and pages full of zeros are skipped.
pub const PAGE: usize = 4096;
/// Generous bound on the console part: 1024 images of 256x256, and the planes.
const MAX_CONSOLE: usize = 72 << 20;

pub struct State {
    pub console: Console,
    /// The libraries, then the cartridge.
    pub modules: Vec<ModuleState>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModuleState {
    /// Raw bits of the mutable globals.
    pub globals: Vec<u64>,
    pub memory: Vec<u8>,
}

/// Identifies a cartridge: a state only loads in the cartridge that made it.
pub fn cart_id(cart: &[u8]) -> u64 {
    crate::fnv(cart.iter().copied())
}

pub fn encode(cart_id: u64, console: &Console, modules: &[ModuleState]) -> Vec<u8> {
    let mut out = Vec::with_capacity(256 * 1024);
    out.extend(MAGIC);
    out.extend(cart_id.to_le_bytes());
    write_pages(&console.to_bytes(), &mut out);
    out.extend((modules.len() as u32).to_le_bytes());
    for ModuleState { globals, memory } in modules {
        out.extend((globals.len() as u32).to_le_bytes());
        out.extend(globals.iter().flat_map(|g| g.to_le_bytes()));
        write_pages(memory, &mut out);
    }
    out
}

fn write_pages(bytes: &[u8], out: &mut Vec<u8>) {
    let used = |page: &&[u8]| page.iter().any(|&b| b != 0);
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend((bytes.chunks(PAGE).filter(used).count() as u32).to_le_bytes());
    for (index, page) in bytes.chunks(PAGE).enumerate().filter(|(_, page)| used(page)) {
        out.extend((index as u32).to_le_bytes());
        out.extend(page);
    }
}

fn read_pages(reader: &mut Reader<'_>) -> Option<Vec<u8>> {
    let (size, count) = (reader.u32()? as usize, reader.u32()?);
    if size > crate::MAX_MEMORY_PAGES as usize * 65536 + MAX_CONSOLE {
        return None;
    }
    let mut bytes = vec![0; size];
    for _ in 0..count {
        let start = (reader.u32()? as usize).checked_mul(PAGE)?;
        let page = bytes.get_mut(start..)?;
        let len = page.len().min(PAGE);
        page[..len].copy_from_slice(reader.take(len)?);
    }
    Some(bytes)
}

/// Whether this cartridge made the state.
pub fn belongs(cart_id: u64, bytes: &[u8]) -> bool {
    let mut reader = Reader(bytes);
    reader.take(4) == Some(MAGIC) && reader.u64() == Some(cart_id)
}

/// `files` are those of the cartridge, given by `picture_files`.
pub fn decode(cart_id: u64, bytes: &[u8], files: &Arc<Files>) -> Result<State, String> {
    let mut reader = Reader(bytes);
    if reader.take(4) != Some(MAGIC) {
        return Err("this is not a save state".into());
    }
    if reader.u64() != Some(cart_id) {
        return Err("this save state belongs to another cartridge, or to another build of it".into());
    }
    read_body(&mut reader, files).ok_or_else(|| "this save state is damaged".into())
}

fn read_body(reader: &mut Reader<'_>, files: &Arc<Files>) -> Option<State> {
    let console = Console::from_bytes(&read_pages(reader)?, files)?;
    let mut modules = Vec::new();
    let mut total = 0;
    for _ in 0..reader.u32()? {
        let count = reader.u32()? as usize;
        let globals = reader.take(count.checked_mul(8)?)?;
        let globals = globals.as_chunks::<8>().0.iter().map(|g| u64::from_le_bytes(*g)).collect();
        let memory = read_pages(reader)?;
        total += memory.len();
        if total > crate::MAX_MEMORY_PAGES as usize * 65536 || !memory.len().is_multiple_of(65536) {
            return None;
        }
        modules.push(ModuleState { globals, memory });
    }
    reader.0.is_empty().then_some(State { console, modules })
}

pub(crate) struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(len)?;
        self.0 = tail;
        Some(head)
    }
    pub fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    pub fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_survives_a_round_trip_and_damage_is_reported() {
        let files = Arc::default();
        let mut console = Console::new();
        console.set_color(3, 0x123456);
        assert!(console.load_image(9, 2, 1, &[4, 5]));
        console.begin_frame(5);
        console.sprite(9, 10, 10, 0);
        console.plane_tiles(2, 3, 3, 8);
        console.scroll_line(2, 4, 5);
        console.transform(3, 1.0, 2.0, 3.0, 4.0);
        console.end_frame();
        console.random();
        console.insert_devices([crate::Device::Xbox; 4]);
        let mut memory = vec![0; 65536];
        memory[5000] = 42;
        let library = ModuleState { globals: vec![], memory: vec![1; 65536] };
        let modules = [library, ModuleState { globals: vec![1, u64::MAX], memory }];
        let file = encode(7, &console, &modules);
        assert!(file.len() < 32 * PAGE);

        let mut state = decode(7, &file, &files).unwrap();
        assert_eq!(state.modules, modules);
        assert_eq!(state.console.frame_hash(), console.frame_hash());
        assert_eq!(state.console.frame(), 1);
        assert_eq!(state.console.button(2), 1);
        assert_eq!(state.console.random(), console.random());
        assert_eq!(state.console.tile(2, 0, 0), -1);
        assert_eq!(state.console.button_name(4), "B");
        state.console.sprite(9, 50, 50, 0);
        state.console.end_frame();
        assert_eq!(state.console.screen()[50 * 320 + 51], 5);

        assert!(decode(8, &file, &files).err().unwrap().contains("another cartridge"));
        for end in (0..file.len()).step_by(997) {
            let _ = decode(7, &file[..end], &files);
        }
        assert!(decode(7, &file[..file.len() - 1], &files).is_err());
    }
}
