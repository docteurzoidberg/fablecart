//! Memory seen by both processes. It has no name in the system: only the game process receives it.

use super::{system::Memory, wire::{PICTURE_BYTES, SOUND_BYTES}};
use std::{io, ptr};

pub struct Shared(pub(super) Memory);

impl Shared {
    pub fn create() -> io::Result<Self> {
        Memory::create().map(Self)
    }

    /// In the game process.
    pub fn given() -> io::Result<Self> {
        Memory::given().map(Self)
    }

    /// The other process may write at any time: these are only copied, never given as slices.
    pub fn read_picture(&self, out: &mut [u8]) {
        assert_eq!(out.len(), PICTURE_BYTES);
        // SAFETY: inside the shared memory. Any byte is a valid value.
        unsafe { ptr::copy_nonoverlapping(self.0.start, out.as_mut_ptr(), PICTURE_BYTES) }
    }

    pub fn read_sound(&self, out: &mut [i16]) {
        assert_eq!(size_of_val(out), SOUND_BYTES);
        // SAFETY: as above.
        unsafe { ptr::copy_nonoverlapping(self.0.start.add(PICTURE_BYTES), out.as_mut_ptr().cast(), SOUND_BYTES) }
    }

    pub fn write_picture(&self, rgba: &[u8]) {
        assert_eq!(rgba.len(), PICTURE_BYTES);
        // SAFETY: as above.
        unsafe { ptr::copy_nonoverlapping(rgba.as_ptr(), self.0.start, PICTURE_BYTES) }
    }

    pub fn write_sound(&self, samples: &[i16]) {
        assert_eq!(size_of_val(samples), SOUND_BYTES);
        // SAFETY: as above.
        unsafe { ptr::copy_nonoverlapping(samples.as_ptr().cast(), self.0.start.add(PICTURE_BYTES), SOUND_BYTES) }
    }
}
