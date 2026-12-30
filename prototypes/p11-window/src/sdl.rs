//! The few functions of SDL2 that the trial needs. The library is looked for when the program starts: the same file then
//! runs on any Linux that has SDL2, whatever its version.

use std::{error::Error, ffi::{CStr, CString, c_char, c_int, c_void}, ptr};

const NAMES: [&str; 2] = ["libSDL2-2.0.so.0", "libSDL2-2.0.so"];
const INIT: u32 = 0x10 | 0x20 | 0x200 | 0x2000; // audio, video, joystick, game controller
const CENTERED: c_int = 0x2FFF_0000;
const FULLSCREEN_DESKTOP: u32 = 0x1001;
const RESIZABLE: u32 = 0x20;
const ACCELERATED: u32 = 0x2;
const VSYNC: u32 = 0x4;
const RGBA_BYTES: u32 = 0x1676_2004;
const STREAMING: c_int = 1;
const SAMPLES_16_BITS: u16 = 0x8010;

pub const QUIT: u32 = 0x100;
pub const KEY_DOWN: u32 = 0x300;
pub const PAD_ADDED: u32 = 0x605;
pub const PAD_REMOVED: u32 = 0x606;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect {
    pub x: c_int,
    pub y: c_int,
    pub w: c_int,
    pub h: c_int,
}

/// Any event: only its kind, and the place of the key for a keyboard event.
#[repr(C, align(8))]
pub struct Event {
    pub kind: u32,
    rest: [u8; 124],
}

impl Event {
    /// Place of the key on the keyboard, and whether the system repeats it.
    pub fn key(&self) -> (i32, bool) {
        let code = [self.rest[12], self.rest[13], self.rest[14], self.rest[15]];
        (i32::from_ne_bytes(code), self.rest[9] != 0)
    }
}

#[repr(C)]
struct AudioSpec {
    rate: c_int,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: *const c_void,
    user: *mut c_void,
}

#[repr(C)]
struct RendererInfo {
    name: *const c_char,
    flags: u32,
    formats: u32,
    list: [u32; 16],
    width: c_int,
    height: c_int,
}

#[repr(C)]
struct DisplayMode {
    format: u32,
    w: c_int,
    h: c_int,
    rate: c_int,
    data: *mut c_void,
}

macro_rules! functions {
    ($($field:ident = $name:literal ($($ty:ty),*) $(-> $result:ty)?;)*) => {
        struct Functions { $($field: unsafe extern "C" fn($($ty),*) $(-> $result)?,)* _library: libloading::Library }
        impl Functions {
            fn load(library: libloading::Library) -> Result<Self, libloading::Error> {
                // SAFETY: these are the types of SDL2, which keeps them for all its versions.
                unsafe { Ok(Self { $($field: *library.get(concat!($name, "\0").as_bytes())?,)* _library: library }) }
            }
        }
    };
}

type Ptr = *mut c_void;
functions! {
    init = "SDL_Init"(u32) -> c_int;
    quit = "SDL_Quit"();
    error = "SDL_GetError"() -> *const c_char;
    hint = "SDL_SetHint"(*const c_char, *const c_char) -> c_int;
    create_window = "SDL_CreateWindow"(*const c_char, c_int, c_int, c_int, c_int, u32) -> Ptr;
    set_fullscreen = "SDL_SetWindowFullscreen"(Ptr, u32) -> c_int;
    window_flags = "SDL_GetWindowFlags"(Ptr) -> u32;
    window_display = "SDL_GetWindowDisplayIndex"(Ptr) -> c_int;
    display_mode = "SDL_GetCurrentDisplayMode"(c_int, *mut DisplayMode) -> c_int;
    show_cursor = "SDL_ShowCursor"(c_int) -> c_int;
    create_renderer = "SDL_CreateRenderer"(Ptr, c_int, u32) -> Ptr;
    renderer_info = "SDL_GetRendererInfo"(Ptr, *mut RendererInfo) -> c_int;
    output_size = "SDL_GetRendererOutputSize"(Ptr, *mut c_int, *mut c_int) -> c_int;
    create_texture = "SDL_CreateTexture"(Ptr, u32, c_int, c_int, c_int) -> Ptr;
    update_texture = "SDL_UpdateTexture"(Ptr, *const Rect, *const c_void, c_int) -> c_int;
    clear = "SDL_RenderClear"(Ptr) -> c_int;
    copy = "SDL_RenderCopy"(Ptr, Ptr, *const Rect, *const Rect) -> c_int;
    present = "SDL_RenderPresent"(Ptr);
    poll = "SDL_PollEvent"(*mut Event) -> c_int;
    keyboard = "SDL_GetKeyboardState"(*mut c_int) -> *const u8;
    open_audio = "SDL_OpenAudioDevice"(*const c_char, c_int, *const AudioSpec, *mut AudioSpec, c_int) -> u32;
    pause_audio = "SDL_PauseAudioDevice"(u32, c_int);
    queue_audio = "SDL_QueueAudio"(u32, *const c_void, u32) -> c_int;
    queued_audio = "SDL_GetQueuedAudioSize"(u32) -> u32;
    audio_driver = "SDL_GetCurrentAudioDriver"() -> *const c_char;
    video_driver = "SDL_GetCurrentVideoDriver"() -> *const c_char;
    pads = "SDL_NumJoysticks"() -> c_int;
    pad_vendor = "SDL_JoystickGetDeviceVendor"(c_int) -> u16;
    pad_product = "SDL_JoystickGetDeviceProduct"(c_int) -> u16;
    is_controller = "SDL_IsGameController"(c_int) -> c_int;
    open_controller = "SDL_GameControllerOpen"(c_int) -> Ptr;
    close_controller = "SDL_GameControllerClose"(Ptr);
    controller_button = "SDL_GameControllerGetButton"(Ptr, c_int) -> u8;
    controller_axis = "SDL_GameControllerGetAxis"(Ptr, c_int) -> i16;
    open_joystick = "SDL_JoystickOpen"(c_int) -> Ptr;
    close_joystick = "SDL_JoystickClose"(Ptr);
    joystick_button = "SDL_JoystickGetButton"(Ptr, c_int) -> u8;
}

/// A gamepad that SDL knows, or one described in `pads.txt`.
pub enum Pad {
    Known(Ptr),
    Described { joystick: Ptr, buttons: Vec<(c_int, u32)> },
}

pub struct Sdl {
    f: Functions,
    window: Ptr,
    renderer: Ptr,
    texture: Ptr,
    audio: u32,
    width: c_int,
    height: c_int,
}

/// What the measures say about the computer.
pub struct Description {
    pub video: String,
    pub renderer: String,
    pub vsync: bool,
    pub size: (i32, i32),
    pub rate: i32,
    pub audio: String,
}

fn text(chars: *const c_char) -> String {
    // SAFETY: SDL gives a text that ends with a zero, or nothing.
    if chars.is_null() { String::new() } else { unsafe { CStr::from_ptr(chars) }.to_string_lossy().into_owned() }
}

impl Sdl {
    /// Opens the window, for pictures of this size, and the sound.
    pub fn open(title: &str, width: usize, height: usize, fullscreen: bool) -> Result<Self, Box<dyn Error>> {
        // SAFETY: loading SDL runs its own start code only.
        let library = NAMES.iter().find_map(|name| unsafe { libloading::Library::new(name) }.ok());
        let library = library.ok_or("SDL2 is missing: install it, its package is often called libsdl2-2.0-0 or SDL2")?;
        let f = Functions::load(library)?;
        let mut sdl = Self { f, window: ptr::null_mut(), renderer: ptr::null_mut(), texture: ptr::null_mut(), audio: 0, width: width as c_int, height: height as c_int };
        // SAFETY: calls of the documented functions of SDL, from one thread, with pointers that live long enough.
        unsafe {
            for (name, value) in [(c"SDL_VIDEO_X11_WMCLASS", c"fablecart"), (c"SDL_APP_NAME", c"Fablecart"), (c"SDL_RENDER_SCALE_QUALITY", c"0")] {
                (sdl.f.hint)(name.as_ptr(), value.as_ptr());
            }
            sdl.check((sdl.f.init)(INIT) == 0, "SDL")?;
            let title = CString::new(title.replace('\0', ""))?;
            let flags = if fullscreen { FULLSCREEN_DESKTOP } else { RESIZABLE };
            sdl.window = (sdl.f.create_window)(title.as_ptr(), CENTERED, CENTERED, sdl.width * 2, sdl.height * 2, flags);
            sdl.check(!sdl.window.is_null(), "window")?;
            sdl.renderer = (sdl.f.create_renderer)(sdl.window, -1, ACCELERATED | VSYNC);
            if sdl.renderer.is_null() {
                eprintln!("no graphics card: drawing with the processor");
                sdl.renderer = (sdl.f.create_renderer)(sdl.window, -1, 0);
            }
            sdl.check(!sdl.renderer.is_null(), "renderer")?;
            sdl.texture = (sdl.f.create_texture)(sdl.renderer, RGBA_BYTES, STREAMING, sdl.width, sdl.height);
            sdl.check(!sdl.texture.is_null(), "texture")?;
            (sdl.f.show_cursor)(0);
            let wanted = AudioSpec { rate: 48_000, format: SAMPLES_16_BITS, channels: 2, silence: 0, samples: 512, padding: 0, size: 0, callback: ptr::null(), user: ptr::null_mut() };
            sdl.audio = (sdl.f.open_audio)(ptr::null(), 0, &wanted, ptr::null_mut(), 0);
            if sdl.audio == 0 {
                eprintln!("no sound: {}", sdl.error());
            } else {
                (sdl.f.pause_audio)(sdl.audio, 0);
            }
        }
        Ok(sdl)
    }

    fn error(&self) -> String {
        // SAFETY: always gives a text.
        text(unsafe { (self.f.error)() })
    }

    fn check(&self, ok: bool, what: &str) -> Result<(), String> {
        if ok { Ok(()) } else { Err(format!("{what}: {}", self.error())) }
    }

    pub fn describe(&self) -> Description {
        let mut info = RendererInfo { name: ptr::null(), flags: 0, formats: 0, list: [0; 16], width: 0, height: 0 };
        let mut mode = DisplayMode { format: 0, w: 0, h: 0, rate: 0, data: ptr::null_mut() };
        // SAFETY: SDL fills these structures, which have its layout.
        unsafe {
            (self.f.renderer_info)(self.renderer, &mut info);
            (self.f.display_mode)((self.f.window_display)(self.window), &mut mode);
            Description {
                video: text((self.f.video_driver)()),
                renderer: text(info.name),
                vsync: info.flags & VSYNC != 0,
                size: (mode.w, mode.h),
                rate: mode.rate,
                audio: if self.audio == 0 { "none".into() } else { text((self.f.audio_driver)()) },
            }
        }
    }

    pub fn event(&self) -> Option<Event> {
        let mut event = Event { kind: 0, rest: [0; 124] };
        // SAFETY: larger than any event of SDL2.
        (unsafe { (self.f.poll)(&mut event) } != 0).then_some(event)
    }

    pub fn toggle_fullscreen(&self) {
        // SAFETY: the window is open.
        unsafe {
            let full = (self.f.window_flags)(self.window) & FULLSCREEN_DESKTOP == FULLSCREEN_DESKTOP;
            (self.f.set_fullscreen)(self.window, if full { 0 } else { FULLSCREEN_DESKTOP });
        }
    }

    pub fn held(&self, key: usize) -> bool {
        // SAFETY: SDL keeps 512 keys for as long as it runs.
        key < 512 && unsafe { *(self.f.keyboard)(ptr::null_mut()).add(key) != 0 }
    }

    /// Shows a picture with whole pixels, all of the same size, as large as possible.
    pub fn show(&self, rgba: &[u8]) {
        assert_eq!(rgba.len(), (self.width * self.height * 4) as usize);
        let (mut w, mut h) = (0, 0);
        // SAFETY: the picture has the size of the texture, checked above.
        unsafe {
            (self.f.update_texture)(self.texture, ptr::null(), rgba.as_ptr().cast(), self.width * 4);
            (self.f.output_size)(self.renderer, &mut w, &mut h);
            let place = place(w, h, self.width, self.height);
            (self.f.clear)(self.renderer);
            (self.f.copy)(self.renderer, self.texture, ptr::null(), &place);
        }
    }

    /// Waits for the screen, when it can.
    pub fn present(&self) {
        // SAFETY: the renderer is open.
        unsafe { (self.f.present)(self.renderer) }
    }

    pub fn play(&self, samples: &[i16]) {
        if self.audio != 0 {
            // SAFETY: SDL copies the samples.
            unsafe { (self.f.queue_audio)(self.audio, samples.as_ptr().cast(), size_of_val(samples) as u32) };
        }
    }

    /// Pairs of samples that wait to be played.
    pub fn waiting(&self) -> usize {
        // SAFETY: the device is open.
        if self.audio == 0 { 0 } else { unsafe { (self.f.queued_audio)(self.audio) as usize / 4 } }
    }

    pub fn has_sound(&self) -> bool {
        self.audio != 0
    }

    /// Opens every gamepad again. `described` has the buttons of those that SDL does not know.
    pub fn pads(&self, old: Vec<Pad>, described: impl Fn(u16, u16) -> Option<Vec<(c_int, u32)>>) -> Vec<Pad> {
        // SAFETY: the old ones are open, and not used after this.
        unsafe {
            for pad in old {
                match pad {
                    Pad::Known(pad) => (self.f.close_controller)(pad),
                    Pad::Described { joystick, .. } => (self.f.close_joystick)(joystick),
                }
            }
            (0..(self.f.pads)()).filter_map(|index| {
                if let Some(buttons) = described((self.f.pad_vendor)(index), (self.f.pad_product)(index)) {
                    let joystick = (self.f.open_joystick)(index);
                    return (!joystick.is_null()).then_some(Pad::Described { joystick, buttons });
                }
                let pad = if (self.f.is_controller)(index) != 0 { (self.f.open_controller)(index) } else { ptr::null_mut() };
                (!pad.is_null()).then_some(Pad::Known(pad))
            }).collect()
        }
    }

    pub fn pad_button(&self, pad: Ptr, button: c_int) -> bool {
        // SAFETY: the pad is open.
        unsafe { (self.f.controller_button)(pad, button) != 0 }
    }

    pub fn pad_axis(&self, pad: Ptr, axis: c_int) -> i16 {
        // SAFETY: the pad is open.
        unsafe { (self.f.controller_axis)(pad, axis) }
    }

    pub fn joystick_button(&self, joystick: Ptr, button: c_int) -> bool {
        // SAFETY: the joystick is open.
        unsafe { (self.f.joystick_button)(joystick, button) != 0 }
    }
}

impl Drop for Sdl {
    fn drop(&mut self) {
        // SAFETY: closes everything that is still open.
        unsafe { (self.f.quit)() }
    }
}

/// Where the picture goes in a window: in the middle, with a whole zoom, or smaller than its size in a tiny window.
fn place(w: c_int, h: c_int, width: c_int, height: c_int) -> Rect {
    let zoom = (w / width).min(h / height);
    let (shown_w, shown_h) = if zoom >= 1 { (width * zoom, height * zoom) } else { (w.min(h * width / height), h.min(w * height / width)) };
    Rect { x: (w - shown_w) / 2, y: (h - shown_h) / 2, w: shown_w, h: shown_h }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_stay_square() {
        for ((w, h), expected) in [((1280, 720), (160, 0, 960, 720)), ((1920, 1080), (320, 60, 1280, 960)), ((330, 250), (5, 5, 320, 240)), ((160, 240), (0, 60, 160, 120))] {
            let Rect { x, y, w, h } = place(w, h, 320, 240);
            assert_eq!((x, y, w, h), expected);
        }
    }
}
