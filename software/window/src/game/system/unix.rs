//! What Linux and Mac have in common.

use super::{Memory, Read};
use crate::game::wire::SHARED_BYTES;
use std::{io::{self, Read as _, Write}, os::{fd::{AsRawFd, OwnedFd}, unix::process::CommandExt}, path::Path, process::{Child, ChildStdin, ChildStdout, Command, Stdio}, ptr, time::Duration};

/// Where the window puts the shared memory.
pub const SHARED_FD: i32 = 3;

pub fn checked(result: libc::c_int) -> io::Result<libc::c_int> {
    if result < 0 { Err(io::Error::last_os_error()) } else { Ok(result) }
}

/// A new place in memory for this file, of `SHARED_BYTES`.
pub fn map(fd: OwnedFd) -> io::Result<Memory> {
    // SAFETY: a place chosen by the system.
    let start = unsafe { libc::mmap(ptr::null_mut(), SHARED_BYTES, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, fd.as_raw_fd(), 0) };
    if start == libc::MAP_FAILED { Err(io::Error::last_os_error()) } else { Ok(Memory { start: start.cast(), fd }) }
}

impl Drop for Memory {
    fn drop(&mut self) {
        // SAFETY: nothing keeps a pointer to it.
        unsafe { libc::munmap(self.start.cast(), SHARED_BYTES) };
    }
}

pub struct Process {
    child: Child,
    to: ChildStdin,
    from: ChildStdout,
}

impl Process {
    /// Without its environment, and with nothing open but its two pipes and the shared memory.
    pub fn spawn(program: &Path, arguments: &[&str], memory: &Memory) -> io::Result<Self> {
        let raw = memory.fd.as_raw_fd();
        let mut command = Command::new(program);
        command.args(arguments).env_clear().stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        // SAFETY: system calls only, between the copy of the process and the start of its program.
        unsafe {
            command.pre_exec(move || {
                // The copy stays open in the new program, unless it already has this number.
                checked(if raw == SHARED_FD { libc::fcntl(raw, libc::F_SETFD, 0) } else { libc::dup2(raw, SHARED_FD) }).map(drop)
            });
        }
        let mut child = command.spawn()?;
        let (to, from) = (child.stdin.take().expect("piped"), child.stdout.take().expect("piped"));
        Ok(Self { child, to, from })
    }

    pub fn to(&mut self) -> &mut impl Write {
        &mut self.to
    }

    /// Adds to `bytes` what came, `most` bytes at most: what a hostile process sends in excess stays in the pipe. Waits for `wait` at most.
    pub fn read(&mut self, bytes: &mut Vec<u8>, most: usize, wait: Duration) -> Read {
        let mut ready = libc::pollfd { fd: self.from.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one description, which lives long enough.
        if unsafe { libc::poll(&mut ready, 1, wait.as_millis() as i32) } <= 0 {
            return Read::Nothing;
        }
        let mut part = [0; 65536];
        let size = part.len().min(most);
        match self.from.read(&mut part[..size]) {
            Ok(0) | Err(_) => Read::End,
            Ok(count) => {
                bytes.extend(&part[..count]);
                Read::Some
            }
        }
    }

    /// How it ended.
    pub fn end(&mut self) -> String {
        self.child.wait().map_or_else(|error| error.to_string(), |status| status.to_string())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
