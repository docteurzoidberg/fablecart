//! The game, in a process that has no right at all, and what the window needs to talk to it.

mod cover;
pub mod link;
pub mod process;
mod sandbox;
mod shared;
#[cfg(feature = "trials")]
mod trials;
pub mod wire;
