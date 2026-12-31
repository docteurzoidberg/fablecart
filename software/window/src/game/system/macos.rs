//! Mac: memory without a name, and a process that closes itself in the sandbox of the system.

use super::unix::{SHARED_FD, checked, map};
pub use super::unix::Process;
use crate::game::wire::SHARED_BYTES;
use std::{error::Error, ffi::{CStr, CString, c_char, c_int}, io, os::fd::{AsRawFd, FromRawFd, OwnedFd}, ptr};

/// Nothing at all: no file, no connection, no other program, no service of the system. What is already open stays open. Apple calls the function old, and
/// has given no other one to a program without its signature; the browsers rely on it.
const NOTHING: &CStr = c"(version 1)(deny default)";

unsafe extern "C" {
    fn sandbox_init(profile: *const c_char, flags: u64, error: *mut *mut c_char) -> c_int;
}

pub struct Memory {
    pub start: *mut u8,
    pub fd: OwnedFd,
}

impl Memory {
    /// Its name is gone at once. Its size can only be chosen once: a game process cannot shorten it.
    pub fn create() -> io::Result<Self> {
        let name = CString::new(format!("/fablecart-{}-{}", std::process::id(), std::time::UNIX_EPOCH.elapsed().map_or(0, |time| time.subsec_nanos()))).expect("no zero");
        // SAFETY: plain system calls, on a memory that this function owns.
        unsafe {
            let fd = OwnedFd::from_raw_fd(checked(libc::shm_open(name.as_ptr(), libc::O_RDWR | libc::O_CREAT | libc::O_EXCL, 0o600))?);
            libc::shm_unlink(name.as_ptr());
            checked(libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC))?;
            checked(libc::ftruncate(fd.as_raw_fd(), SHARED_BYTES as libc::off_t))?;
            map(fd)
        }
    }

    /// In the game process: the one of the window. Everything else that would be open is closed.
    pub fn given() -> io::Result<Self> {
        // SAFETY: closes what the window did not mean to give, before anything is opened here. The window put the memory there.
        unsafe {
            for other in SHARED_FD + 1..libc::getdtablesize().min(4096) {
                libc::close(other);
            }
            map(OwnedFd::from_raw_fd(SHARED_FD))
        }
    }
}

/// Closes the process in. Says what the system could do.
pub fn close_in() -> Result<String, Box<dyn Error>> {
    let mut why = ptr::null_mut();
    // SAFETY: texts that end with a zero; the message is only read when there is one.
    unsafe {
        let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        libc::setrlimit(libc::RLIMIT_CORE, &none);
        if sandbox_init(NOTHING.as_ptr(), 0, &mut why) != 0 {
            let why = if why.is_null() { "no reason".into() } else { CStr::from_ptr(why).to_string_lossy() };
            return Err(format!("the sandbox of the system refuses: {why}").into());
        }
    }
    Ok("the sandbox of the system".into())
}
