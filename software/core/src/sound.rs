//! Sound: 16 voices, an echo and a music player.
//!
//! Everything is computed with integers, one block per frame, so that every host
//! gives the same samples. The tables come from `libm`, which is the same everywhere.

#[path = "sound_text.rs"]
mod text;

use crate::{Console, Kind, beginning, state::Reader, work};
use std::sync::OnceLock;
use text::{Bank, Cell, Instrument, SEMITONE, Wave};
pub use text::{note_name, without_comments};

pub const RATE: i64 = 48_000;
/// Stereo samples in one frame.
pub const BLOCK: usize = 800;
pub const VOICES: usize = 16;
pub const MAX_SAMPLES: usize = 64;
/// Sound memory, for all samples together.
pub const MAX_SOUND_BYTES: usize = 2 * 1024 * 1024;
/// Samples in one millisecond: pitch and duration are updated at this pace.
const TICK: i64 = RATE / 1000;
/// Kept for the reports in one frame, and the longest name among them.
const MAX_EVENTS: usize = 4096;
const MAX_NAME: usize = 64;
const FULL: i64 = 1 << 24;
const OCTAVE: i64 = 12 * SEMITONE;
/// Kept by songs, so that effects are heard first.
const MUSIC_PRIORITY: i64 = 3;

struct Tables {
    /// Phase steps of the highest octave.
    steps: Vec<u32>,
    sine: Vec<i32>,
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| Tables {
        steps: (0..OCTAVE)
            .map(|i| {
                let semitones = 120.0 + i as f64 / SEMITONE as f64;
                (440.0 * libm::exp2((semitones - 69.0) / 12.0) * 4294967296.0 / RATE as f64) as u32
            })
            .collect(),
        sine: (0..1024).map(|i| (libm::sin(f64::from(i) * core::f64::consts::TAU / 1024.0) * 32767.0) as i32).collect(),
    })
}

/// How much the phase moves at each sample: a full turn is 2^32.
fn phase_step(pitch: i64) -> u32 {
    let pitch = pitch.clamp(0, 11 * OCTAVE - 1);
    tables().steps[(pitch % OCTAVE) as usize] >> (10 - pitch / OCTAVE)
}

fn sine(phase: u32) -> i32 {
    tables().sine[(phase >> 22) as usize]
}

fn shortened(name: &str) -> String {
    beginning(name, MAX_NAME).to_owned()
}

#[derive(Clone, Default)]
struct Sample {
    rate: u32,
    data: Vec<i16>,
}

macro_rules! voice {
    ($($(#[$doc:meta])* $field:ident),*) => {
        /// Only numbers of one type: saving a voice is then trivial.
        #[derive(Clone, Default, Debug)]
        struct Voice { $($(#[$doc])* $field: i64),* }
        impl Voice {
            fn all(&mut self) -> Vec<&mut i64> { vec![$(&mut self.$field),*] }
        }
    };
}

voice! {
    /// 0: free, 1: attack, 2: decay, 3: sustain, 4: release.
    stage,
    instrument,
    /// 0 for an effect, or the track number plus one.
    track,
    /// Loudness reached by the envelope, up to `FULL`.
    level,
    /// Pitch asked by the game, or -1 for the notes of the sound.
    pitch,
    /// Pitch gained by the slide, in 1/1000 of the pitch unit.
    slid,
    phase,
    /// Current phase step, or sample step.
    step,
    /// Position in the sample, 32 bits after the point.
    position,
    /// State of the noise generator, which is also its current value.
    noise,
    volume,
    pan,
    /// Samples since the start.
    age,
    /// Age of the release, or 0 to hold.
    length,
    priority,
    serial
}

#[derive(Clone, Default)]
struct Music {
    /// Song number plus one, or 0.
    song: u32,
    looped: bool,
    step: u32,
    /// Samples before the next step, and the fraction lost so far.
    left: u32,
    fraction: u32,
}

/// Something worth telling to somebody who cannot hear.
#[derive(Clone, Debug, PartialEq)]
pub enum SoundEvent {
    Effect { name: String, pitch: i64, volume: i64 },
    Note { song: String, name: String, pitch: i64 },
    /// `by` took the voice of `name`.
    Cut { name: String, by: String },
    /// Every voice was busy with something more important.
    Refused { name: String },
    /// Samples beyond the limit in this frame.
    Clipped { count: u32 },
}

#[derive(Default)]
pub struct Sound {
    text: String,
    bank: Bank,
    samples: Vec<Sample>,
    voices: Vec<Voice>,
    music: Music,
    serial: i64,
    echo: Vec<i16>,
    echo_position: usize,
    /// The last frame: left and right, one after the other.
    output: Vec<i16>,
    /// Filled when somebody asked for it.
    pub events: Option<Vec<SoundEvent>>,
}

impl Sound {
    pub fn new() -> Self {
        Self { voices: vec![Voice::default(); VOICES], samples: vec![Sample::default(); MAX_SAMPLES], output: vec![0; BLOCK * 2], ..Default::default() }
    }

    pub fn busy_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.stage > 0).count()
    }

    pub fn output(&self) -> &[i16] {
        &self.output
    }

    /// Replaces every sound and song. Whatever was playing stops.
    pub fn load(&mut self, text: &str) -> Result<(), String> {
        self.bank = text::parse(text)?;
        self.text = text.to_owned();
        self.voices.fill(Voice::default());
        self.music = Music::default();
        Ok(())
    }

    pub fn load_sample(&mut self, sample: i32, rate: i32, data: Vec<i16>) -> Result<(), String> {
        let index = usize::try_from(sample).ok().filter(|i| *i < MAX_SAMPLES);
        let index = index.ok_or_else(|| format!("sample {sample} does not exist: use 0 to {}", MAX_SAMPLES - 1))?;
        if !(1000..=RATE as i32).contains(&rate) {
            return Err(format!("sample {sample}: the rate must be from 1000 to {RATE}, got {rate}"));
        }
        let others: usize = self.samples.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, s)| s.data.len()).sum();
        let bytes = (others + data.len()) * 2;
        if bytes > MAX_SOUND_BYTES {
            return Err(format!("sample {sample}: {} KB of samples, the limit is {} KB", bytes / 1024, MAX_SOUND_BYTES / 1024));
        }
        self.samples[index] = Sample { rate: rate as u32, data };
        Ok(())
    }

    /// Starts a sound. Returns a number that names it, or 0 when no voice was available.
    pub fn play(&mut self, name: &str, pitch: Option<i64>, volume: i64, pan: i64) -> Result<i32, String> {
        let instrument = self.find(name)?;
        self.check_sample(instrument)?;
        let sound = &self.bank.instruments[instrument];
        let (priority, length) = (sound.priority, sound.length);
        let shown = pitch.unwrap_or(sound.notes[0]);
        let Some(index) = self.take_voice(priority, name) else { return Ok(0) };
        self.trace(|| SoundEvent::Effect { name: shortened(name), pitch: shown, volume });
        let voice = &mut self.voices[index];
        *voice = Voice { volume, pan, length: length * TICK, priority, ..Voice::default() };
        Ok(self.start(index, instrument, pitch))
    }

    fn find(&self, name: &str) -> Result<usize, String> {
        let known = &self.bank.instruments;
        known.iter().position(|i| i.name == name).ok_or_else(|| format!("no sound is named \"{name}\", known sounds: {}", text::names(known)))
    }

    /// A missing sample would be silent, which nobody would notice in a report.
    fn check_sample(&self, instrument: usize) -> Result<(), String> {
        let sound = &self.bank.instruments[instrument];
        match sound.wave {
            Wave::Sample(n) if self.samples[n].data.is_empty() => {
                Err(format!("sound \"{}\" needs sample {n}, which is not loaded", sound.name))
            }
            _ => Ok(()),
        }
    }

    /// Changes a sound that is still playing.
    pub fn tune(&mut self, id: i32, pitch: Option<i64>, volume: i64, pan: i64) {
        if let Some(voice) = self.voice(id) {
            voice.pitch = pitch.unwrap_or(voice.pitch);
            if volume >= 0 {
                voice.volume = volume;
            }
            if pan >= -100 {
                voice.pan = pan;
            }
        }
    }

    pub fn stop(&mut self, id: i32) {
        if let Some(voice) = self.voice(id) {
            voice.stage = 4;
        }
    }

    fn voice(&mut self, id: i32) -> Option<&mut Voice> {
        let voice = self.voices.get_mut((id & 15) as usize)?;
        (voice.stage > 0 && voice.track == 0 && voice.serial == i64::from(id >> 4)).then_some(voice)
    }

    pub fn play_music(&mut self, name: &str, looped: bool) -> Result<(), String> {
        let song = self.bank.songs.iter().position(|s| s.name == name).ok_or_else(|| {
            let known: Vec<_> = self.bank.songs.iter().map(|s| s.name.as_str()).collect();
            format!("no song is named \"{name}\", known songs: {}", if known.is_empty() { "none".into() } else { known.join(", ") })
        })?;
        self.bank.songs[song].tracks.iter().try_for_each(|t| self.check_sample(t.instrument))?;
        self.stop_music();
        self.music = Music { song: song as u32 + 1, looped, ..Music::default() };
        Ok(())
    }

    pub fn stop_music(&mut self) {
        self.music = Music::default();
        for voice in self.voices.iter_mut().filter(|v| v.stage > 0 && v.track > 0) {
            voice.stage = 4;
            voice.track = -1;
        }
    }

    /// Finds a free voice, or cuts the least important one.
    fn take_voice(&mut self, priority: i64, name: &str) -> Option<usize> {
        if let Some(free) = self.voices.iter().position(|v| v.stage == 0) {
            return Some(free);
        }
        let weakest = (0..VOICES).min_by_key(|&i| {
            let voice = &self.voices[i];
            (voice.stage != 4, voice.priority, voice.serial)
        })?;
        let voice = &self.voices[weakest];
        if voice.stage != 4 && voice.priority > priority {
            self.trace(|| SoundEvent::Refused { name: shortened(name) });
            return None;
        }
        if voice.stage != 4 {
            let cut = shortened(&self.bank.instruments[voice.instrument as usize].name);
            self.trace(|| SoundEvent::Cut { name: cut, by: shortened(name) });
        }
        Some(weakest)
    }

    fn start(&mut self, index: usize, instrument: usize, pitch: Option<i64>) -> i32 {
        // 27 bits, so that the number stays positive.
        self.serial = self.serial % 0x7ff_fffe + 1;
        let voice = &mut self.voices[index];
        voice.stage = 1;
        voice.instrument = instrument as i64;
        voice.pitch = pitch.unwrap_or(-1);
        voice.serial = self.serial;
        voice.noise = 0x1234_5678;
        (self.serial as i32) << 4 | index as i32
    }

    fn trace(&mut self, event: impl FnOnce() -> SoundEvent) {
        if let Some(events) = self.events.as_mut().filter(|e| e.len() < MAX_EVENTS) {
            events.push(event());
        }
    }

    /// Computes the sound of one frame. Returns the work that it took.
    pub fn render(&mut self) -> u64 {
        let mut voices = 0;
        let mut mixed = [[0i32; 2]; BLOCK];
        let mut sent = [[0i32; 2]; BLOCK];
        let mut at = 0;
        while at < BLOCK {
            if self.music.song > 0 && self.music.left == 0 {
                self.music_step();
            }
            let count = if self.music.song > 0 { (self.music.left as usize).min(BLOCK - at) } else { BLOCK - at };
            for voice in self.voices.iter_mut().filter(|v| v.stage > 0) {
                let instrument = &self.bank.instruments[voice.instrument as usize];
                let sample = if let Wave::Sample(n) = instrument.wave { Some(&self.samples[n]) } else { None };
                voice.mix(instrument, sample, &mut mixed[at..at + count], &mut sent[at..at + count]);
                voices += count as u64;
            }
            if self.music.song > 0 {
                self.music.left -= count as u32;
            }
            at += count;
        }
        self.add_echo(&mut mixed, &sent);
        let mut clipped = 0;
        for (value, out) in mixed.as_flattened().iter().zip(&mut self.output) {
            *out = (*value).clamp(-32768, 32767) as i16;
            clipped += u32::from(i32::from(*out) != *value);
        }
        if clipped > 0 {
            self.trace(|| SoundEvent::Clipped { count: clipped });
        }
        voices * work::VOICE / BLOCK as u64 + if self.echo.is_empty() { 0 } else { work::ECHO }
    }

    fn add_echo(&mut self, mixed: &mut [[i32; 2]], sent: &[[i32; 2]]) {
        // Nothing to do until a sound uses the echo.
        if self.echo.is_empty() && sent.as_flattened().iter().all(|s| *s == 0) {
            return;
        }
        let (delay, feedback, volume) = self.bank.echo;
        self.echo.resize((delay * TICK) as usize * 2, 0);
        for (out, input) in mixed.iter_mut().zip(sent) {
            if self.echo_position >= self.echo.len() {
                self.echo_position = 0;
            }
            for side in 0..2 {
                let slot = &mut self.echo[self.echo_position + side];
                let late = i32::from(*slot);
                out[side] += late * volume as i32 / 100;
                *slot = (input[side] + late * feedback as i32 / 100).clamp(-32768, 32767) as i16;
            }
            self.echo_position += 2;
        }
    }

    fn music_step(&mut self) {
        let song = self.bank.songs[self.music.song as usize - 1].clone_header();
        if self.music.step as usize >= song.length {
            if !self.music.looped {
                return self.stop_music();
            }
            self.music.step = 0;
        }
        let total = RATE as u32 * 60 + self.music.fraction;
        let parts = (song.tempo * song.steps) as u32;
        (self.music.left, self.music.fraction) = (total / parts, total % parts);
        let step = self.music.step as usize;
        self.music.step += 1;
        for index in 0..song.tracks {
            let track = &self.bank.songs[self.music.song as usize - 1].tracks[index];
            let (cell, instrument) = (track.cells[step % track.cells.len()], track.instrument);
            let owner = index as i64 + 1;
            let current = self.voices.iter().position(|v| v.stage > 0 && v.track == owner);
            match cell {
                Cell::Hold => {}
                Cell::Rest => {
                    if let Some(voice) = current {
                        self.voices[voice].stage = 4;
                    }
                }
                Cell::Note(pitch, loud) => {
                    let name = self.bank.instruments[instrument].name.clone();
                    let shown = pitch.unwrap_or(self.bank.instruments[instrument].notes[0]);
                    let Some(index) = current.or_else(|| self.take_voice(MUSIC_PRIORITY, &name)) else { continue };
                    let song = &self.bank.songs[self.music.song as usize - 1].name;
                    if let Some(events) = self.events.as_mut().filter(|e| e.len() < MAX_EVENTS) {
                        events.push(SoundEvent::Note { song: shortened(song), name: shortened(&name), pitch: shown });
                    }
                    let voice = &mut self.voices[index];
                    // The loudness goes on from where the previous note was, to avoid a click.
                    let level = if current.is_some() { voice.level } else { 0 };
                    *voice = Voice { level, track: owner, volume: if loud { 100 } else { 80 }, priority: MUSIC_PRIORITY, ..Voice::default() };
                    self.start(index, instrument, pitch);
                }
            }
        }
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        let mut number = |value: i64| out.extend(value.to_le_bytes());
        number(self.text.len() as i64);
        number(self.serial);
        for value in [self.music.song, u32::from(self.music.looped), self.music.step, self.music.left, self.music.fraction] {
            number(i64::from(value));
        }
        for voice in &mut self.voices.clone() {
            for value in voice.all() {
                number(*value);
            }
        }
        number(self.echo.len() as i64);
        number(self.echo_position as i64);
        for sample in &self.samples {
            number(i64::from(sample.rate));
            number(sample.data.len() as i64);
        }
        out.extend(self.text.as_bytes());
        for block in self.samples.iter().map(|s| &s.data).chain([&self.echo, &self.output]) {
            out.extend(block.iter().flat_map(|v| v.to_le_bytes()));
        }
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Option<Self> {
        let mut number = || reader.u64().map(|v| v as i64);
        let small = |value: i64| u32::try_from(value).ok();
        let mut sound = Self::new();
        let text_length = usize::try_from(number()?).ok()?;
        sound.serial = number()?;
        sound.music = Music {
            song: small(number()?)?,
            looped: number()? != 0,
            step: small(number()?)?,
            left: small(number()?)?,
            fraction: small(number()?)?,
        };
        for voice in &mut sound.voices {
            for value in voice.all() {
                *value = number()?;
            }
        }
        let echo = usize::try_from(number()?).ok()?;
        sound.echo_position = usize::try_from(number()?).ok()?;
        let mut lengths = Vec::new();
        for sample in &mut sound.samples {
            sample.rate = small(number()?)?;
            lengths.push(usize::try_from(number()?).ok()?);
        }
        sound.text = std::str::from_utf8(reader.take(text_length)?).ok()?.to_owned();
        sound.bank = text::parse(&sound.text).ok()?;
        let mut block = |length: usize| {
            let bytes = reader.take(length.checked_mul(2)?)?;
            Some(bytes.as_chunks::<2>().0.iter().map(|v| i16::from_le_bytes(*v)).collect::<Vec<_>>())
        };
        for (sample, length) in sound.samples.iter_mut().zip(lengths) {
            sample.data = block(length)?;
        }
        sound.echo = block(echo)?;
        sound.output = block(BLOCK * 2)?;
        // Whatever a damaged file says, playing must not panic.
        let known = sound.bank.instruments.len() as i64;
        let valid = sound.voices.iter().all(|v| (0..=4).contains(&v.stage) && (v.stage == 0 || (0..known).contains(&v.instrument)))
            && sound.voices.iter_mut().all(|v| v.all().iter().all(|n| n.unsigned_abs() < 1 << 56))
            && sound.voices.iter().all(|v| (0..=FULL).contains(&v.level))
            && sound.music.song as usize <= sound.bank.songs.len()
            && sound.music.fraction < 1 << 20
            && sound.echo.len().is_multiple_of(2)
            && sound.echo_position.is_multiple_of(2);
        valid.then_some(sound)
    }
}

/// What the player needs from a song, without borrowing it.
struct Header {
    tempo: i64,
    steps: i64,
    length: usize,
    tracks: usize,
}

impl text::Song {
    fn clone_header(&self) -> Header {
        Header { tempo: self.tempo, steps: self.steps, length: self.length, tracks: self.tracks.len() }
    }
}

/// Smooths the jump of a square or saw wave, which would hiss on high notes.
fn smooth(phase: u32, step: u32) -> i64 {
    let step = u64::from(step.max(1));
    let (phase, end) = (u64::from(phase), 1u64 << 32);
    if phase < step {
        let x = ((phase << 15) / step) as i64;
        2 * x - (x * x >> 15) - 32768
    } else if phase > end - step {
        let x = (((end - phase) << 15) / step) as i64;
        (x * x >> 15) - 2 * x + 32768
    } else {
        0
    }
}

impl Voice {
    /// Once per millisecond: duration, slide, vibrato and note sequence.
    fn tick(&mut self, sound: &Instrument, sample: Option<&Sample>) {
        if self.length > 0 && self.age >= self.length && self.stage < 4 {
            self.stage = 4;
        }
        let index = (self.age / TICK / sound.step) as usize;
        let base = if self.pitch >= 0 { self.pitch } else { sound.notes[index.min(sound.notes.len() - 1)] };
        // The remainder first: a sound may be held for hours.
        let turn = (self.age * sound.speed % RATE * (1 << 32) / RATE) as u32;
        let vibrato = sound.vibrato * SEMITONE / 100 * i64::from(sine(turn)) / 32768;
        self.slid += sound.slide * SEMITONE;
        let pitch = base + self.slid / 1000 + vibrato;
        self.step = match sample {
            Some(sample) => {
                let natural = (u64::from(sample.rate) << 32) / RATE as u64;
                (natural as u128 * u128::from(phase_step(pitch)) / u128::from(phase_step(60 * SEMITONE))) as i64
            }
            // Noise needs many random values per period to sound like noise.
            None if sound.wave == Wave::Noise => i64::from(phase_step(pitch).saturating_mul(16)),
            None => i64::from(phase_step(pitch)),
        };
    }

    /// Moves the loudness by one sample. Returns false when the sound is over.
    fn envelope(&mut self, sound: &Instrument) -> bool {
        let speed = |milliseconds: i64, least: i64| FULL / (milliseconds.max(least) * TICK);
        let sustain = FULL * sound.sustain / 100;
        match self.stage {
            1 => {
                self.level += speed(sound.attack, 1);
                if self.level >= FULL {
                    (self.level, self.stage) = (FULL, 2);
                }
            }
            2 => {
                self.level -= speed(sound.decay, 1);
                if self.level <= sustain {
                    (self.level, self.stage) = (sustain, 3);
                }
            }
            3 => {}
            _ => self.level -= speed(sound.release, 4),
        }
        self.level > 0
    }

    fn wave(&mut self, sound: &Instrument, sample: Option<&Sample>) -> Option<i64> {
        let phase = self.phase as u32;
        let step = self.step as u32;
        let (next, wrapped) = phase.overflowing_add(step);
        let value = match &sound.wave {
            Wave::Square(duty) => {
                let width = ((duty << 32) / 100) as u32;
                let high = if phase < width { 32767 } else { -32768 };
                let edges = smooth(phase, step) - smooth(phase.wrapping_sub(width), step);
                // Centered, and lowered to be as loud as a sine.
                (high + edges - (duty * 2 - 100) * 32768 / 100) * 6 / 10
            }
            Wave::Saw => (i64::from(phase >> 16) - 32768 - smooth(phase, step)) * 6 / 10,
            Wave::Triangle => {
                let position = i64::from(phase >> 15);
                (if position < 65536 { position } else { 131071 - position }) * 2 - 65536
            }
            .clamp(-32768, 32767),
            Wave::Sine => i64::from(sine(phase)),
            Wave::Drawn(shape) => i64::from(shape[(phase >> 27) as usize]),
            Wave::Noise => {
                if wrapped {
                    let mut x = self.noise as u32;
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    self.noise = i64::from(x);
                }
                (i64::from(self.noise as u32 >> 16) - 32768) * 6 / 10
            }
            Wave::Sample(_) => {
                let data = &sample?.data;
                let mut index = (self.position >> 32) as usize;
                if index >= data.len() {
                    if !sound.looped || data.is_empty() {
                        return None;
                    }
                    index %= data.len();
                    self.position = (index as i64) << 32 | self.position & 0xffff_ffff;
                }
                let next = data.get(index + 1).or(if sound.looped { data.first() } else { None });
                let (a, b) = (i64::from(data[index]), i64::from(next.copied().unwrap_or(0)));
                let part = (self.position & 0xffff_ffff) >> 17;
                self.position += self.step;
                a + ((b - a) * part >> 15)
            }
        };
        self.phase = i64::from(next);
        Some(value)
    }

    fn mix(&mut self, sound: &Instrument, sample: Option<&Sample>, mixed: &mut [[i32; 2]], sent: &mut [[i32; 2]]) {
        // Volumes follow the ear: half the volume is a quarter of the signal.
        // Two voices at full volume reach the limit.
        let square = |percent: i64| percent.clamp(0, 100).pow(2);
        let gain = 16384 * square(sound.volume) / 10_000 * square(self.volume) / 10_000;
        let pan = (sound.pan + self.pan).clamp(-100, 100);
        let gains = [gain * (100 - pan.max(0)) / 100, gain * (100 + pan.min(0)) / 100];
        for (out, echo) in mixed.iter_mut().zip(sent) {
            if self.age % TICK == 0 {
                self.tick(sound, sample);
            }
            self.age += 1;
            let value = if self.envelope(sound) { self.wave(sound, sample) } else { None };
            let Some(value) = value else {
                *self = Voice::default();
                return;
            };
            let level = self.level >> 9;
            let value = value * (level * level >> 15) >> 15;
            for side in 0..2 {
                let part = (value * gains[side] >> 15) as i32;
                out[side] += part;
                echo[side] += part * sound.echo as i32 / 100;
            }
        }
    }
}

/// The ABI: names and files come as bytes, errors stay available in `last_error`.
impl Console {
    fn sound_answer(&mut self, result: Result<i32, String>) -> i32 {
        result.unwrap_or_else(|message| {
            self.last_error = message;
            -1
        })
    }

    /// Returns -1 when the text is wrong.
    pub fn load_sounds(&mut self, text: &[u8]) -> i32 {
        self.count(Kind::Other, text.len() as u64 * 40);
        let result = self.sound.load(&String::from_utf8_lossy(text)).map(|()| 0);
        self.sound_answer(result)
    }

    pub fn load_wav(&mut self, sample: i32, file: &[u8]) -> i32 {
        self.count(Kind::Other, file.len() as u64 * 4);
        let result = read_wav(file).and_then(|(rate, data)| self.sound.load_sample(sample, rate, data)).map(|()| 0);
        self.sound_answer(result)
    }

    /// `data` holds signed 16-bit values.
    pub fn load_sample(&mut self, sample: i32, rate: i32, data: &[u8]) -> i32 {
        self.count(Kind::Other, data.len() as u64 * 4);
        let data = data.as_chunks::<2>().0.iter().map(|v| i16::from_le_bytes(*v)).collect();
        let result = self.sound.load_sample(sample, rate, data).map(|()| 0);
        self.sound_answer(result)
    }

    /// `note` is in semitones, 60 is C4; below 0, the usual note of the sound.
    /// Returns the number of the sound, 0 when every voice is busy with something
    /// more important, or -1 when the sound does not exist.
    pub fn play_sound(&mut self, name: &[u8], note: f32, volume: i32, pan: i32) -> i32 {
        self.count(Kind::Other, work::NAME);
        let result = self.sound.play(&String::from_utf8_lossy(name), pitch(note), i64::from(volume), i64::from(pan));
        self.sound_answer(result)
    }

    /// A note below 0, a volume below 0 or a pan below -100 stay as they are.
    pub fn tune_sound(&mut self, sound: i32, note: f32, volume: i32, pan: i32) {
        self.sound.tune(sound, pitch(note), i64::from(volume), i64::from(pan));
    }

    pub fn stop_sound(&mut self, sound: i32) {
        self.sound.stop(sound);
    }

    pub fn play_music(&mut self, name: &[u8], looped: i32) -> i32 {
        let result = self.sound.play_music(&String::from_utf8_lossy(name), looped != 0).map(|()| 0);
        self.count(Kind::Other, work::SONG);
        self.sound_answer(result)
    }

    pub fn stop_music(&mut self) {
        self.sound.stop_music();
    }
}

fn pitch(note: f32) -> Option<i64> {
    // Also refuses NaN.
    (note >= 0.0).then(|| (f64::from(note.min(131.0)) * SEMITONE as f64) as i64)
}

/// Reads a WAV file: 8, 16 or 24 bits, mixed down to one channel.
pub fn read_wav(bytes: &[u8]) -> Result<(i32, Vec<i16>), String> {
    let mut reader = Reader(bytes);
    if reader.take(4) != Some(b"RIFF") || reader.take(4).is_none() || reader.take(4) != Some(b"WAVE") {
        return Err("this is not a WAV file".into());
    }
    let mut format = None;
    while let (Some(name), Some(size)) = (reader.take(4), reader.u32()) {
        // The last chunk of some files is shorter than announced.
        let size = (size as usize).min(reader.0.len());
        let chunk = reader.take(size).unwrap_or_default();
        reader.take(size % 2);
        let number = |at: usize| chunk.get(at..at + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]));
        if name == b"fmt " {
            let rate = i32::from(number(4)) | i32::from(number(6)) << 16;
            format = Some((number(0), usize::from(number(2)), rate, number(14)));
        } else if name == b"data" {
            let Some((kind, channels, rate, bits)) = format else { break };
            if !matches!(kind, 1 | 0xfffe) || !matches!(bits, 8 | 16 | 24) || channels == 0 {
                return Err("this WAV file is not supported: use 8, 16 or 24 bits, without compression".into());
            }
            let width = usize::from(bits / 8);
            let value = |bytes: &[u8]| match width {
                1 => (i32::from(bytes[0]) - 128) << 8,
                _ => i32::from(i16::from_le_bytes([bytes[width - 2], bytes[width - 1]])),
            };
            let mono = |frame: &[u8]| (frame.chunks_exact(width).map(value).sum::<i32>() / channels as i32) as i16;
            return Ok((rate, chunk.chunks_exact(width * channels).map(mono).collect()));
        }
    }
    Err("this WAV file holds no sound".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(text: &str) -> Sound {
        let mut sound = Sound::new();
        sound.load(text).unwrap();
        sound.events = Some(vec![]);
        sound
    }

    fn listen(sound: &mut Sound, frames: usize) -> Vec<i32> {
        (0..frames)
            .flat_map(|_| {
                sound.render();
                sound.output().chunks(2).map(|s| i32::from(s[0])).collect::<Vec<_>>()
            })
            .collect()
    }

    fn peak(samples: &[i32]) -> i32 {
        samples.iter().map(|s| s.abs()).max().unwrap_or(0)
    }

    #[test]
    fn a_note_has_the_right_frequency_and_ends() {
        for wave in ["square", "triangle", "saw", "sine"] {
            let mut sound = with(&format!("sound a wave={wave} note=A4 length=1000 release=10 sustain=100"));
            sound.play("a", None, 100, 0).unwrap();
            let samples = listen(&mut sound, 60);
            let turns = samples.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
            assert!((438..=442).contains(&turns), "{wave}: {turns}");
            assert!(peak(&samples) > 2000, "{wave}: {}", peak(&samples));
            let mean = samples.iter().sum::<i32>() / samples.len() as i32;
            assert!(mean.abs() < 60, "{wave}: {mean}");
            assert_eq!(peak(&listen(&mut sound, 10)[2000..]), 0, "{wave}");
        }
    }

    #[test]
    fn a_state_continues_with_the_same_samples() {
        let mut sound = with(
            "echo delay=120\nsound a wave=saw echo=60 vibrato=30 slide=5\nsound n wave=noise echo=20\nsound s sample=3 loop=yes\n\
             sound w shape=0123456789abcdeffedcba9876543210\nsong x tempo=133\na: C4 - E4! . \nn: x . x .\ns: x - - -\nw: C2 C3 C4 C5",
        );
        assert_eq!(sound.play_music("x", true), Err("sound \"s\" needs sample 3, which is not loaded".into()));
        sound.load_sample(3, 22050, (0..150_000).map(|i| (i % 500 * 60) as i16).collect()).unwrap();
        sound.play_music("x", true).unwrap();
        sound.play("s", None, 100, 0).unwrap();
        listen(&mut sound, 250);
        sound.play("a", Some(70 * SEMITONE), 80, -40).unwrap();
        listen(&mut sound, 3);
        let mut bytes = Vec::new();
        sound.write(&mut bytes);
        let mut copy = Sound::read(&mut Reader(&bytes)).unwrap();
        assert_eq!(copy.output(), sound.output());
        let expected = listen(&mut sound, 200);
        assert!(peak(&expected) > 1000);
        assert!(listen(&mut copy, 200) == expected);
        // The beginning holds the numbers, the rest is mostly samples.
        for position in (0..4000).step_by(7).chain((4000..bytes.len()).step_by(9973)) {
            let mut damaged = bytes.clone();
            damaged[position] ^= 0xff;
            if let Some(mut sound) = Sound::read(&mut Reader(&damaged)) {
                listen(&mut sound, 2);
            }
        }
    }

    #[test]
    fn effects_cut_music_first_and_the_report_tells() {
        let mut sound = with("sound a length=hold volume=100 sustain=100\nsound low priority=1\nsong s\na: C4 - - -");
        sound.play_music("s", true).unwrap();
        sound.render();
        let ids: Vec<i32> = (0..15).map(|_| sound.play("a", None, 100, 0).unwrap()).collect();
        assert_eq!(sound.play("low", None, 100, 0), Ok(0));
        assert!(sound.play("a", None, 100, 0).unwrap() > 0);
        listen(&mut sound, 5);
        let events = sound.events.take().unwrap();
        assert!(events.contains(&SoundEvent::Refused { name: "low".into() }));
        assert!(events.contains(&SoundEvent::Cut { name: "a".into(), by: "a".into() }));
        assert!(events.iter().any(|e| matches!(e, SoundEvent::Clipped { .. })));
        sound.stop(ids[3]);
        sound.tune(ids[4], Some(i64::from(i32::MAX)), 0, 0);
        sound.tune(ids[5], None, -1, i64::from(i32::MIN));
        listen(&mut sound, 10);
        assert_eq!(sound.voices.iter().filter(|v| v.stage > 0).count(), 15);
        // The voice is used again: its old number means nothing any more.
        let id = sound.play("a", None, 100, 0).unwrap();
        sound.stop(ids[3]);
        assert!(id != ids[3] && sound.voice(id).unwrap().stage < 4);
    }

    #[test]
    fn music_keeps_time_and_stops_at_the_end() {
        let mut sound = with("sound a wave=noise decay=20 sustain=0\nsong s tempo=125\na: x . . . x . . .");
        sound.play_music("s", false).unwrap();
        let samples = listen(&mut sound, 70);
        // 125 beats per minute: one beat every 23040 samples.
        let first_after = |from: usize| from + samples[from..].iter().position(|s| *s != 0).unwrap();
        assert!(first_after(0) < 5 && (23040..23050).contains(&first_after(10_000)));
        assert_eq!((sound.music.song, sound.events.as_ref().unwrap().len()), (0, 2));
    }

    #[test]
    fn wav_files_are_mixed_down() {
        let mut wav = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\x22\x56\0\0\0\0\0\0\x04\0\x10\0LIST\x03\0\0\0abc\0data\x08\0\0\0".to_vec();
        for value in [100i16, 300, -5, -7] {
            wav.extend(value.to_le_bytes());
        }
        assert_eq!(read_wav(&wav), Ok((22050, vec![200, -6])));
        for end in 0..wav.len() - 4 {
            let _ = read_wav(&wav[..end]);
        }
        assert!(read_wav(b"nothing").is_err());
        assert!(Sound::new().load_sample(0, 48000, vec![0; MAX_SOUND_BYTES]).err().unwrap().contains("the limit is 2048 KB"));
    }
}
