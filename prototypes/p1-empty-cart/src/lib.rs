//! Smallest possible cartridge: it only proves that the toolchain works.

/// Called once, after the cartridge is loaded.
#[unsafe(no_mangle)]
pub extern "C" fn init() {}

/// Called once per frame, 60 times per second.
#[unsafe(no_mangle)]
pub extern "C" fn update() {}
