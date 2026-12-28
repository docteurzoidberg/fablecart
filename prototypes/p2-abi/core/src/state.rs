//! Save states: everything needed to continue a game, in one portable file.
//! A state saved by one host loads in the other.

use crate::Console;

const MAGIC: &[u8; 4] = b"FCS0";
/// Memory is stored by pages of this size, and pages full of zeros are skipped.
pub const PAGE: usize = 4096;

pub struct State {
    pub console: Console,
    /// Raw bits of the mutable globals.
    pub globals: Vec<u64>,
    pub memory: Vec<u8>,
}

/// Identifies a cartridge: a state only loads in the cartridge that made it.
pub fn cart_id(cart: &[u8]) -> u64 {
    crate::fnv(cart.iter().copied())
}

pub fn encode(cart_id: u64, console: &Console, globals: &[u64], memory: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(256 * 1024);
    out.extend(MAGIC);
    out.extend(cart_id.to_le_bytes());
    let console = console.to_bytes();
    out.extend((console.len() as u32).to_le_bytes());
    out.extend(console);
    out.extend((globals.len() as u32).to_le_bytes());
    out.extend(globals.iter().flat_map(|g| g.to_le_bytes()));
    out.extend((memory.len() as u32).to_le_bytes());
    for (index, page) in memory.chunks(PAGE).enumerate() {
        if page.iter().any(|&b| b != 0) {
            out.extend((index as u32).to_le_bytes());
            out.extend(page);
        }
    }
    out
}

pub fn decode(cart_id: u64, bytes: &[u8]) -> Result<State, String> {
    let mut reader = Reader(bytes);
    if reader.take(4) != Some(MAGIC) {
        return Err("this is not a save state".into());
    }
    if reader.u64() != Some(cart_id) {
        return Err("this save state belongs to another cartridge, or to another build of it".into());
    }
    read_body(&mut reader).ok_or_else(|| "this save state is damaged".into())
}

fn read_body(reader: &mut Reader<'_>) -> Option<State> {
    let size = reader.u32()? as usize;
    let console = Console::from_bytes(reader.take(size)?)?;
    let count = reader.u32()? as usize;
    let globals = reader.take(count.checked_mul(8)?)?;
    let globals = globals.as_chunks::<8>().0.iter().map(|g| u64::from_le_bytes(*g)).collect();
    let size = reader.u32()? as usize;
    if size > crate::MAX_MEMORY_PAGES as usize * 65536 || !size.is_multiple_of(65536) {
        return None;
    }
    let mut memory = vec![0; size];
    while !reader.0.is_empty() {
        let start = (reader.u32()? as usize).checked_mul(PAGE)?;
        memory.get_mut(start..start + PAGE)?.copy_from_slice(reader.take(PAGE)?);
    }
    Some(State { console, globals, memory })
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
        let mut console = Console::new();
        console.set_color(3, 0x123456);
        assert!(console.load_sprite(9, 2, 1, &[4, 5]));
        console.sprite(9, 10, 10, 0);
        console.begin_frame(5);
        console.end_frame();
        console.random();
        let mut memory = vec![0; 65536];
        memory[5000] = 42;
        let file = encode(7, &console, &[1, u64::MAX], &memory);
        assert!(file.len() < crate::PIXELS + 4 * PAGE);

        let mut state = decode(7, &file).unwrap();
        assert_eq!((state.globals, state.memory), (vec![1, u64::MAX], memory));
        assert_eq!(state.console.frame_hash(), console.frame_hash());
        assert_eq!(state.console.frame(), 1);
        assert_eq!(state.console.button(2), 1);
        assert_eq!(state.console.random(), console.random());
        state.console.sprite(9, 50, 50, 0);
        assert_eq!(state.console.screen()[50 * 320 + 51], 5);

        assert!(decode(8, &file).err().unwrap().contains("another cartridge"));
        for end in 0..file.len() {
            let _ = decode(7, &file[..end]);
        }
        assert!(decode(7, &file[..file.len() - 1]).is_err());
    }
}
