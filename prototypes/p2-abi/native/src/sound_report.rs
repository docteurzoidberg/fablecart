//! What a game sounded like, for somebody who reads: an agent cannot listen.

use console_core::{BLOCK, Sound, SoundEvent, VOICES, note_name};
use std::{collections::BTreeMap, fmt::Write};

const FULL: f64 = 32768.0;
/// Below this level, nobody hears anything: -60 dB.
const SILENT: f64 = FULL / 1000.0;
/// Shorter silences are not worth a line.
const LONG_SILENCE: u32 = 30;

#[derive(Default)]
pub struct SoundReport {
    first: u32,
    frame: u32,
    samples: Vec<i16>,
    events: Vec<(u32, SoundEvent)>,
    voices: usize,
}

impl SoundReport {
    pub fn new(first: u32) -> Self {
        Self { first, frame: first, ..Default::default() }
    }

    pub fn record(&mut self, sound: &mut Sound) {
        self.samples.extend(sound.output());
        self.voices = self.voices.max(sound.busy_voices());
        let events = sound.events.replace(Vec::new()).unwrap_or_default();
        self.events.extend(events.into_iter().map(|e| (self.frame, e)));
        self.frame += 1;
    }

    /// 48 kHz, stereo, 16 bits.
    pub fn wav(&self) -> Vec<u8> {
        let size = self.samples.len() as u32 * 2;
        let mut out = b"RIFF".to_vec();
        out.extend((size + 36).to_le_bytes());
        out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        out.extend(48_000u32.to_le_bytes());
        out.extend(192_000u32.to_le_bytes());
        out.extend(b"\x04\0\x10\0data");
        out.extend(size.to_le_bytes());
        out.extend(self.samples.iter().flat_map(|s| s.to_le_bytes()));
        out
    }

    pub fn peak_percent(&self) -> f64 {
        f64::from(self.samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0)) * 100.0 / FULL
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        let mut line = |text: String| writeln!(out, "{text}").expect("writing to a string");
        let frames = self.frame - self.first;
        line(format!("frames {} to {}: {:.1} seconds", self.first, self.frame, f64::from(frames) / 60.0));
        line(format!("peak level: {:.0}%, average loudness: {:.1}%", self.peak_percent(), loudness(&self.samples) * 100.0 / FULL));
        line(format!("voices: {} of {VOICES} at most", self.voices));

        let clipped: Vec<_> = self.events.iter().filter_map(|(f, e)| if let SoundEvent::Clipped { count } = e { Some((*f, *count)) } else { None }).collect();
        if let (Some(first), Some(worst)) = (clipped.first(), clipped.iter().max_by_key(|c| c.1)) {
            line(format!(
                "WARNING clipping: {} frames are too loud, first at frame {}, worst at frame {} ({} samples): lower some volumes",
                clipped.len(), first.0, worst.0, worst.1
            ));
        }
        // The same problem over and over takes one line.
        let mut problems: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        for (frame, event) in &self.events {
            let text = match event {
                SoundEvent::Cut { name, by } => format!("WARNING cut: \"{name}\" lost its voice to \"{by}\""),
                SoundEvent::Refused { name } => format!("WARNING not played: \"{name}\", every voice was more important"),
                _ => continue,
            };
            problems.entry(text).or_insert((*frame, 0)).1 += 1;
        }
        for (text, (frame, count)) in problems {
            line(format!("{text}, {count} times, first at frame {frame}"));
        }
        for (from, to) in self.silences() {
            line(format!("silence: frames {from} to {to}"));
        }

        let mut played: BTreeMap<String, u32> = BTreeMap::new();
        for (_, event) in &self.events {
            match event {
                SoundEvent::Effect { name, .. } => *played.entry(format!("sound \"{name}\"")).or_default() += 1,
                SoundEvent::Note { song, name, .. } => *played.entry(format!("song \"{song}\", \"{name}\"")).or_default() += 1,
                _ => {}
            }
        }
        for (name, count) in played {
            line(format!("played {name}: {count} times"));
        }

        line("\nframe  what".into());
        let mut index = 0;
        while index < self.events.len() {
            let frame = self.events[index].0;
            let end = index + self.events[index..].iter().take_while(|(f, _)| *f == frame).count();
            let texts: Vec<_> = self.events[index..end].iter().map(|(_, e)| describe(e)).collect();
            line(format!("{frame:5}  {}", texts.join(", ")));
            index = end;
        }
        out
    }

    fn silences(&self) -> Vec<(u32, u32)> {
        let mut found = Vec::new();
        let mut start = None;
        let quiet = self.samples.chunks(BLOCK * 2).map(|frame| loudness(frame) < SILENT).chain([false]);
        for (frame, quiet) in (self.first..).zip(quiet) {
            match (quiet, start) {
                (true, None) => start = Some(frame),
                (false, Some(from)) => {
                    if frame - from >= LONG_SILENCE {
                        found.push((from, frame));
                    }
                    start = None;
                }
                _ => {}
            }
        }
        found
    }
}

fn loudness(samples: &[i16]) -> f64 {
    let sum: f64 = samples.iter().map(|s| f64::from(*s).powi(2)).sum();
    (sum / samples.len().max(1) as f64).sqrt()
}

fn describe(event: &SoundEvent) -> String {
    match event {
        SoundEvent::Effect { name, pitch, volume } => format!("sound {name} {} volume {volume}", note_name(*pitch)),
        SoundEvent::Note { name, pitch, .. } => format!("{name} {}", note_name(*pitch)),
        SoundEvent::Cut { name, by } => format!("CUT {name} by {by}"),
        SoundEvent::Refused { name } => format!("NOT PLAYED {name}"),
        SoundEvent::Clipped { count } => format!("CLIPPED {count} samples"),
    }
}
