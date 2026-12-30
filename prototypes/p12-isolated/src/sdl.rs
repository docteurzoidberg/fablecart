//! The window, the sound and the gamepads, with SDL3, which is built into the program.

use sdl3_sys::everything::*;
use std::{error::Error, ffi::{CStr, CString, c_char, c_int}, mem::MaybeUninit, ptr};

pub const QUIT: u32 = SDL_EVENT_QUIT.0;
pub const KEY_DOWN: u32 = SDL_EVENT_KEY_DOWN.0;
pub const PAD_ADDED: u32 = SDL_EVENT_JOYSTICK_ADDED.0;
pub const PAD_REMOVED: u32 = SDL_EVENT_JOYSTICK_REMOVED.0;
/// Size of a character of `write`, in pixels of the console.
const LETTER: usize = 8;

/// Any event: its kind, and the place of the key for a keyboard event.
pub struct Event {
    pub kind: u32,
    key: (i32, bool),
}

impl Event {
    /// Place of the key on the keyboard, and whether the system repeats it.
    pub fn key(&self) -> (i32, bool) {
        self.key
    }
}

/// A gamepad that SDL knows, or one described in `pads.txt`.
pub enum Pad {
    Known(*mut SDL_Gamepad),
    Described { joystick: *mut SDL_Joystick, buttons: Vec<(c_int, u32)> },
}

pub struct Sdl {
    window: *mut SDL_Window,
    renderer: *mut SDL_Renderer,
    texture: *mut SDL_Texture,
    audio: *mut SDL_AudioStream,
    width: c_int,
    height: c_int,
}

/// What the measures say about the computer.
pub struct Description {
    pub video: String,
    pub renderer: String,
    pub vsync: bool,
    pub size: (i32, i32),
    pub rate: f32,
    pub audio: String,
}

fn text(chars: *const c_char) -> String {
    // SAFETY: SDL gives a text that ends with a zero, or nothing.
    if chars.is_null() { String::new() } else { unsafe { CStr::from_ptr(chars) }.to_string_lossy().into_owned() }
}

fn c_text(text: &str) -> CString {
    CString::new(text.replace('\0', "")).expect("no zero left")
}

fn check(ok: bool, what: &str) -> Result<(), String> {
    if ok { Ok(()) } else { Err(format!("{what}: {}", text(SDL_GetError()))) }
}

/// The list that SDL allocated, as a vector.
///
/// # Safety
/// `list` comes from a function of SDL that gives a list to free, of `count` items.
unsafe fn owned<T: Copy>(list: *mut T, count: c_int) -> Vec<T> {
    if list.is_null() {
        return Vec::new();
    }
    // SAFETY: given by the caller.
    unsafe {
        let items = std::slice::from_raw_parts(list, count as usize).to_vec();
        SDL_free(list.cast());
        items
    }
}

impl Sdl {
    /// Opens the window, for pictures of this size, and the sound.
    pub fn open(title: &str, width: usize, height: usize, fullscreen: bool) -> Result<Self, Box<dyn Error>> {
        let mut sdl = Self { window: ptr::null_mut(), renderer: ptr::null_mut(), texture: ptr::null_mut(), audio: ptr::null_mut(), width: width as c_int, height: height as c_int };
        // SAFETY: calls of the documented functions of SDL, from one thread, with pointers that live long enough.
        unsafe {
            SDL_SetAppMetadata(c"Fablecart".as_ptr(), ptr::null(), c"fablecart".as_ptr());
            SDL_SetHint(SDL_HINT_AUDIO_DEVICE_SAMPLE_FRAMES, c"512".as_ptr());
            check(SDL_Init(SDL_INIT_AUDIO | SDL_INIT_VIDEO | SDL_INIT_JOYSTICK | SDL_INIT_GAMEPAD), "SDL")?;
            let flags = if fullscreen { SDL_WINDOW_FULLSCREEN } else { SDL_WINDOW_RESIZABLE };
            sdl.window = SDL_CreateWindow(c_text(title).as_ptr(), sdl.width * 2, sdl.height * 2, flags);
            check(!sdl.window.is_null(), "window")?;
            sdl.renderer = SDL_CreateRenderer(sdl.window, ptr::null());
            check(!sdl.renderer.is_null(), "renderer")?;
            if !SDL_SetRenderVSync(sdl.renderer, 1) {
                eprintln!("this screen does not give its rhythm");
            }
            sdl.texture = SDL_CreateTexture(sdl.renderer, SDL_PIXELFORMAT_RGBA32, SDL_TEXTUREACCESS_STREAMING, sdl.width, sdl.height);
            check(!sdl.texture.is_null(), "texture")?;
            SDL_SetTextureScaleMode(sdl.texture, SDL_SCALEMODE_NEAREST);
            SDL_SetTextureBlendMode(sdl.texture, SDL_BLENDMODE_NONE);
            SDL_HideCursor();
            let wanted = SDL_AudioSpec { format: SDL_AUDIO_S16, channels: 2, freq: 48_000 };
            sdl.audio = SDL_OpenAudioDeviceStream(SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK, &wanted, None, ptr::null_mut());
            if sdl.audio.is_null() {
                eprintln!("no sound: {}", text(SDL_GetError()));
            } else {
                SDL_ResumeAudioStreamDevice(sdl.audio);
            }
        }
        Ok(sdl)
    }

    pub fn describe(&self) -> Description {
        // SAFETY: the window and the renderer are open.
        unsafe {
            let mode = SDL_GetCurrentDisplayMode(SDL_GetDisplayForWindow(self.window)).as_ref();
            let mut vsync = 0;
            SDL_GetRenderVSync(self.renderer, &mut vsync);
            Description {
                video: text(SDL_GetCurrentVideoDriver()),
                renderer: text(SDL_GetRendererName(self.renderer)),
                vsync: vsync != 0,
                size: mode.map_or((0, 0), |mode| (mode.w, mode.h)),
                rate: mode.map_or(0.0, |mode| mode.refresh_rate),
                audio: if self.audio.is_null() { "none".into() } else { text(SDL_GetCurrentAudioDriver()) },
            }
        }
    }

    pub fn set_title(&self, title: &str) {
        // SAFETY: the window is open.
        unsafe { SDL_SetWindowTitle(self.window, c_text(title).as_ptr()) };
    }

    pub fn event(&self) -> Option<Event> {
        let mut event = MaybeUninit::<SDL_Event>::zeroed();
        // SAFETY: SDL fills the event, and its kind says which part may be read.
        unsafe {
            if !SDL_PollEvent(event.as_mut_ptr()) {
                return None;
            }
            let event = event.assume_init();
            let kind = event.r#type;
            let key = if kind == KEY_DOWN { (event.key.scancode.0 as i32, event.key.repeat) } else { (0, false) };
            Some(Event { kind, key })
        }
    }

    pub fn toggle_fullscreen(&self) {
        // SAFETY: the window is open.
        unsafe { SDL_SetWindowFullscreen(self.window, SDL_GetWindowFlags(self.window) & SDL_WINDOW_FULLSCREEN == 0) };
    }

    pub fn held(&self, key: usize) -> bool {
        let mut count = 0;
        // SAFETY: SDL keeps this list for as long as it runs, and gives its size.
        unsafe {
            let keys = SDL_GetKeyboardState(&mut count);
            key < count as usize && *keys.add(key)
        }
    }

    /// Gives a new picture to the graphics card.
    pub fn picture(&self, rgba: &[u8]) {
        assert_eq!(rgba.len(), (self.width * self.height * 4) as usize);
        // SAFETY: the picture has the size of the texture, checked above.
        unsafe { SDL_UpdateTexture(self.texture, ptr::null(), rgba.as_ptr().cast(), self.width * 4) };
    }

    /// Draws the last picture with whole pixels, all of the same size, as large as possible. `light` goes from 0 to 255.
    pub fn show(&self, light: u8) {
        let (mut w, mut h) = (0, 0);
        // SAFETY: the renderer is open.
        unsafe {
            SDL_GetRenderOutputSize(self.renderer, &mut w, &mut h);
            let (x, y, w, h) = place(w, h, self.width, self.height);
            let place = SDL_FRect { x: x as f32, y: y as f32, w: w as f32, h: h as f32 };
            SDL_SetRenderDrawColor(self.renderer, 0, 0, 0, 255);
            SDL_RenderClear(self.renderer);
            SDL_SetTextureColorMod(self.texture, light, light, light);
            SDL_RenderTexture(self.renderer, self.texture, ptr::null(), &place);
        }
    }

    /// Writes over the picture, in the middle, on several lines if it is long.
    pub fn write(&self, message: &str) {
        let (mut w, mut h) = (0, 0);
        // SAFETY: the renderer is open.
        unsafe {
            SDL_GetRenderOutputSize(self.renderer, &mut w, &mut h);
            let (x, y, shown, _) = place(w, h, self.width, self.height);
            let scale = shown as f32 / self.width as f32;
            SDL_SetRenderDrawColor(self.renderer, 255, 255, 255, 255);
            SDL_SetRenderScale(self.renderer, scale, scale);
            let lines = lines(message, self.width as usize / LETTER - 2);
            let top = (self.height as usize - lines.len() * (LETTER + 4)) / 2;
            for (index, line) in lines.iter().enumerate() {
                let left = (self.width as usize - line.chars().count() * LETTER) / 2;
                SDL_RenderDebugText(self.renderer, x as f32 / scale + left as f32, y as f32 / scale + (top + index * (LETTER + 4)) as f32, c_text(line).as_ptr());
            }
            SDL_SetRenderScale(self.renderer, 1.0, 1.0);
        }
    }

    /// Waits for the screen, when it can.
    pub fn present(&self) {
        // SAFETY: the renderer is open.
        unsafe { SDL_RenderPresent(self.renderer) };
    }

    pub fn play(&self, samples: &[i16]) {
        if !self.audio.is_null() {
            // SAFETY: SDL copies the samples.
            unsafe { SDL_PutAudioStreamData(self.audio, samples.as_ptr().cast(), size_of_val(samples) as c_int) };
        }
    }

    /// Pairs of samples that wait to be played.
    pub fn waiting(&self) -> usize {
        // SAFETY: the stream is open.
        if self.audio.is_null() { 0 } else { unsafe { SDL_GetAudioStreamQueued(self.audio) as usize / 4 } }
    }

    pub fn has_sound(&self) -> bool {
        !self.audio.is_null()
    }

    /// Opens every gamepad again. `described` has the buttons of those that SDL does not know.
    pub fn pads(&self, old: Vec<Pad>, described: impl Fn(u16, u16) -> Option<Vec<(c_int, u32)>>) -> Vec<Pad> {
        // SAFETY: the old ones are open, and not used after this.
        unsafe {
            for pad in old {
                match pad {
                    Pad::Known(pad) => SDL_CloseGamepad(pad),
                    Pad::Described { joystick, .. } => SDL_CloseJoystick(joystick),
                }
            }
            let mut count = 0;
            let list = SDL_GetJoysticks(&mut count);
            owned(list, count).into_iter().filter_map(|id| {
                if let Some(buttons) = described(SDL_GetJoystickVendorForID(id), SDL_GetJoystickProductForID(id)) {
                    let joystick = SDL_OpenJoystick(id);
                    return (!joystick.is_null()).then_some(Pad::Described { joystick, buttons });
                }
                let pad = if SDL_IsGamepad(id) { SDL_OpenGamepad(id) } else { ptr::null_mut() };
                (!pad.is_null()).then_some(Pad::Known(pad))
            }).collect()
        }
    }

    pub fn pad_button(&self, pad: *mut SDL_Gamepad, button: c_int) -> bool {
        // SAFETY: the pad is open.
        unsafe { SDL_GetGamepadButton(pad, SDL_GamepadButton(button)) }
    }

    pub fn pad_axis(&self, pad: *mut SDL_Gamepad, axis: c_int) -> i16 {
        // SAFETY: the pad is open.
        unsafe { SDL_GetGamepadAxis(pad, SDL_GamepadAxis(axis)) }
    }

    pub fn joystick_button(&self, joystick: *mut SDL_Joystick, button: c_int) -> bool {
        // SAFETY: the joystick is open.
        unsafe { SDL_GetJoystickButton(joystick, button) }
    }
}

impl Drop for Sdl {
    fn drop(&mut self) {
        // SAFETY: closes everything that is still open.
        unsafe { SDL_Quit() }
    }
}

/// Where the picture goes in a window, as x, y, width and height: in the middle, with a whole zoom, or smaller than its size in a
/// tiny window.
fn place(w: c_int, h: c_int, width: c_int, height: c_int) -> (c_int, c_int, c_int, c_int) {
    let zoom = (w / width).min(h / height);
    let (shown_w, shown_h) = if zoom >= 1 { (width * zoom, height * zoom) } else { (w.min(h * width / height), h.min(w * height / width)) };
    ((w - shown_w) / 2, (h - shown_h) / 2, shown_w, shown_h)
}

/// Cuts between words. A word longer than a line is cut too.
fn lines(message: &str, most: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for paragraph in message.lines() {
        let mut line = String::new();
        for word in paragraph.split(' ') {
            for part in word.chars().collect::<Vec<_>>().chunks(most) {
                let part: String = part.iter().collect();
                if !line.is_empty() && line.chars().count() + 1 + part.chars().count() > most {
                    lines.push(std::mem::take(&mut line));
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line += &part;
            }
        }
        lines.push(line);
    }
    lines.truncate(16);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_stay_square() {
        for ((w, h), expected) in [((1280, 720), (160, 0, 960, 720)), ((1920, 1080), (320, 60, 1280, 960)), ((330, 250), (5, 5, 320, 240)), ((160, 240), (0, 60, 160, 120))] {
            assert_eq!(place(w, h, 320, 240), expected);
        }
    }

    #[test]
    fn long_messages_are_cut() {
        assert_eq!(lines("one two three", 7), ["one two", "three"]);
        assert_eq!(lines("abcdefgh ij\n\nk", 4), ["abcd", "efgh", "ij", "", "k"]);
        assert_eq!(lines(&"x ".repeat(5000), 4).len(), 16);
    }
}
