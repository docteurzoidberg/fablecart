//! Asks for an ABI version that does not exist: a host must refuse to load it.

#[link(wasm_import_module = "console_v9")]
unsafe extern "C" {
    safe fn fly();
}

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    fly();
}

#[unsafe(no_mangle)]
pub extern "C" fn update() {}
