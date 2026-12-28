//! Never returns from frame 10: checks that a host can stop a stuck cartridge.

static mut FRAME: u32 = 0;

#[unsafe(no_mangle)]
pub extern "C" fn init() {}

#[unsafe(no_mangle)]
pub extern "C" fn update() {
    unsafe {
        FRAME += 1;
        #[allow(clippy::while_immutable_condition)]
        while FRAME > 10 {
            std::hint::black_box(FRAME);
        }
    }
}
