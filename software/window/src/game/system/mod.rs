//! What each system gives: memory seen by two processes, a program that is watched while it answers, and the walls around it.
//!
//! The same names on every system: `Memory` (`create`, `given`, `start`), `Process` (`spawn`, `send`, `read`, `end`) and `close_in`.

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod one;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod one;
#[cfg(windows)]
#[path = "windows.rs"]
mod one;
#[cfg(unix)]
mod unix;

pub use one::*;

/// What came from the other process.
pub enum Read {
    Nothing,
    Some,
    /// It is gone, or closed its side.
    End,
}
