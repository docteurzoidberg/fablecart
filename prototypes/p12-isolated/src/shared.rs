//! Memory seen by both processes. It has no name in the system: only the game process receives it.

use crate::wire::{PICTURE_BYTES, SHARED_BYTES, SOUND_BYTES};
use std::{io, os::fd::{AsRawFd, FromRawFd, OwnedFd}, ptr};

pub struct Shared(*mut u8);

fn checked(result: libc::c_int) -> io::Result<libc::c_int> {
    if result < 0 { Err(io::Error::last_os_error()) } else { Ok(result) }
}

/// The size cannot change any more: a game process that shortens the file would make the window crash.
pub fn create() -> io::Result<OwnedFd> {
    // SAFETY: plain system calls, on a file that this function owns.
    unsafe {
        let fd = OwnedFd::from_raw_fd(checked(libc::memfd_create(c"fablecart".as_ptr(), libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING))?);
        checked(libc::ftruncate(fd.as_raw_fd(), SHARED_BYTES as libc::off_t))?;
        checked(libc::fcntl(fd.as_raw_fd(), libc::F_ADD_SEALS, libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_SEAL))?;
        Ok(fd)
    }
}

impl Shared {
    pub fn open(fd: &OwnedFd) -> io::Result<Self> {
        // SAFETY: a new place in memory, of the size of the file.
        let start = unsafe { libc::mmap(ptr::null_mut(), SHARED_BYTES, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, fd.as_raw_fd(), 0) };
        if start == libc::MAP_FAILED { Err(io::Error::last_os_error()) } else { Ok(Self(start.cast())) }
    }

    /// The other process may write at any time: these are only copied, never given as slices.
    pub fn read_picture(&self, out: &mut [u8]) {
        assert_eq!(out.len(), PICTURE_BYTES);
        // SAFETY: inside the shared memory. Any byte is a valid value.
        unsafe { ptr::copy_nonoverlapping(self.0, out.as_mut_ptr(), PICTURE_BYTES) }
    }

    pub fn read_sound(&self, out: &mut [i16]) {
        assert_eq!(size_of_val(out), SOUND_BYTES);
        // SAFETY: as above.
        unsafe { ptr::copy_nonoverlapping(self.0.add(PICTURE_BYTES), out.as_mut_ptr().cast(), SOUND_BYTES) }
    }

    pub fn write_picture(&self, rgba: &[u8]) {
        assert_eq!(rgba.len(), PICTURE_BYTES);
        // SAFETY: as above.
        unsafe { ptr::copy_nonoverlapping(rgba.as_ptr(), self.0, PICTURE_BYTES) }
    }

    pub fn write_sound(&self, samples: &[i16]) {
        assert_eq!(size_of_val(samples), SOUND_BYTES);
        // SAFETY: as above.
        unsafe { ptr::copy_nonoverlapping(samples.as_ptr().cast(), self.0.add(PICTURE_BYTES), SOUND_BYTES) }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        // SAFETY: nothing keeps a pointer to it.
        unsafe { libc::munmap(self.0.cast(), SHARED_BYTES) };
    }
}
