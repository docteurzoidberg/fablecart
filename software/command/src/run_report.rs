//! Everything an agent wants to know about a run: pictures, values, messages, sound and speed.

use crate::{places::slashes, sound_report::SoundReport};
use console_core::{Console, FULL_LOAD, HEIGHT, KINDS, PIXELS, TURNS_PER_SECOND, WIDTH, font};
use native::machine::Spent;
use serde_json::json;
use std::{collections::BTreeMap, error::Error, fs, path::{Path, PathBuf}, time::Duration};

const MAX_SHOTS: usize = 24;
/// Changes listed for one value. Beyond that, the list keeps some of them, spread over the run.
const MAX_CHANGES: usize = 30;
/// Messages listed in the report. The file of `--log` has them all.
const MAX_MESSAGES: usize = 200;
const COLUMNS: usize = 3;
/// Height of the frame number above each picture of the sheet.
const LABEL: usize = 14;
/// Pictures that stay the same this long are worth a line.
const STILL: u32 = 120;
/// Kinds of work listed in the report.
const MOST_EXPENSIVE: usize = 6;

/// Reads `60,120,200-260/20`.
pub fn frame_list(text: &str) -> Result<Vec<u32>, String> {
    let error = || format!("\"{text}\" is not a list of frames: write 60,120 or 200-260/20");
    let number = |t: &str| t.trim().parse::<u32>().map_err(|_| error());
    let mut frames = Vec::new();
    for part in text.split(',') {
        let (range, step) = part.split_once('/').unwrap_or((part, "1"));
        let (first, last) = range.split_once('-').unwrap_or((range, range));
        let step = number(step)?.max(1);
        frames.extend((number(first)?..=number(last)?).step_by(step as usize).take(MAX_SHOTS + 1));
    }
    frames.sort_unstable();
    frames.dedup();
    if frames.len() > MAX_SHOTS { Err(format!("{MAX_SHOTS} pictures at most in one run")) } else { Ok(frames) }
}

pub fn picture(console: &Console) -> Vec<u8> {
    let mut rgba = vec![0; PIXELS * 4];
    console.write_rgba(&mut rgba);
    rgba
}

pub fn write_png(path: &Path, rgba: &[u8], width: usize, height: usize) -> Result<(), Box<dyn Error>> {
    let mut encoder = png::Encoder::new(fs::File::create(path)?, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header()?.write_image_data(rgba)?;
    Ok(())
}

struct Watched {
    first: f64,
    last: f64,
    least: f64,
    most: f64,
    changes: Vec<(u32, f64)>,
}

pub struct RunReport {
    wanted: Vec<u32>,
    folder: PathBuf,
    shots: Vec<(u32, Vec<u8>)>,
    values: BTreeMap<String, Watched>,
    pub sound: SoundReport,
    first: Option<u32>,
    last: u32,
    total: Duration,
    slowest: (Duration, u32),
    /// Names of the libraries, then of the game, in the order of their work.
    pub modules: Vec<String>,
    /// Points of each module, then of each kind of work of the console, in all the frames.
    work: Vec<u64>,
    /// The same in the frame with the most points, and that frame.
    heaviest: (Vec<u64>, u32),
    /// Points of a load of 100 percent for this game.
    pub full_load: u64,
    /// Frames with more points than that, and the first one.
    over: (u32, u32),
    /// Turns that the game waited because of its work, and the first frame that made it wait.
    waits: (u32, u32),
    /// Most sprites in a frame, and that frame.
    sprites: (usize, u32),
    previous: Vec<u8>,
    still_since: u32,
    still: Vec<(u32, u32)>,
}

impl RunReport {
    pub fn new(shots: &[u32], folder: &str) -> Self {
        Self {
            wanted: shots.to_vec(),
            folder: folder.into(),
            shots: Vec::new(),
            values: BTreeMap::new(),
            sound: SoundReport::new(0),
            first: None,
            last: 0,
            total: Duration::ZERO,
            slowest: (Duration::ZERO, 0),
            modules: Vec::new(),
            work: Vec::new(),
            heaviest: (Vec::new(), 0),
            full_load: FULL_LOAD,
            over: (0, 0),
            waits: (0, 0),
            sprites: (0, 0),
            previous: Vec::new(),
            still_since: 0,
            still: Vec::new(),
        }
    }

    pub fn record(&mut self, frame: u32, spent: Duration, console: &mut Console) -> Result<(), Box<dyn Error>> {
        self.first.get_or_insert(frame);
        self.last = frame;
        self.total += spent;
        self.slowest = self.slowest.max((spent, frame));
        self.sound.record(&mut console.sound);
        if console.sprite_count > self.sprites.0 {
            self.sprites = (console.sprite_count, frame);
        }
        for (name, value) in console.watched.replace(Vec::new()).unwrap_or_default() {
            let entry = self.values.entry(name).or_insert(Watched { first: value, last: f64::NAN, least: value, most: value, changes: Vec::new() });
            // NaN is never equal to itself: the first value always counts as a change.
            if entry.last != value {
                entry.changes.push((frame, value));
            }
            (entry.last, entry.least, entry.most) = (value, entry.least.min(value), entry.most.max(value));
        }
        if self.previous != console.screen() {
            self.end_still(frame);
            self.previous = console.screen().to_vec();
            self.still_since = frame;
        }
        if self.wanted.contains(&frame) {
            let rgba = picture(console);
            write_png(&self.shot_path(frame), &rgba, WIDTH, HEIGHT)?;
            self.shots.push((frame, rgba));
        }
        Ok(())
    }

    pub fn record_work(&mut self, frame: u32, spent: &Spent) {
        // Without the count, the rest would look like the whole.
        if spent.code.is_empty() {
            return;
        }
        let parts: Vec<u64> = spent.code.iter().copied().chain(KINDS.iter().map(|(kind, _)| spent.console.of(*kind))).collect();
        self.work.resize(parts.len(), 0);
        for (sum, points) in self.work.iter_mut().zip(&parts) {
            *sum += points;
        }
        if spent.total() > self.full_load {
            self.over = (self.over.0 + 1, if self.over.0 == 0 { frame } else { self.over.1 });
        }
        if self.heaviest.0.is_empty() || spent.total() > self.heaviest.0.iter().sum() {
            self.heaviest = (parts, frame);
        }
    }

    /// `turns` is what comes after the frame before the next one.
    pub fn record_waits(&mut self, frame: u32, turns: u32) {
        let slower = turns.saturating_sub(self.usual_turns() - 1);
        if slower > 0 {
            self.waits = (self.waits.0 + slower, if self.waits.0 == 0 { frame } else { self.waits.1 });
        }
    }

    /// Turns of a frame that is not too heavy: 2 at 30 frames a second.
    fn usual_turns(&self) -> u32 {
        (self.full_load / FULL_LOAD) as u32
    }

    /// Seconds that the game lost because of its work.
    fn seconds_lost(&self) -> f64 {
        (f64::from(self.waits.0) * 100.0 / f64::from(TURNS_PER_SECOND)).round() / 100.0
    }

    /// The load, and what costs the most.
    fn load(&self, frames: u32) -> serde_json::Value {
        if self.work.is_empty() {
            return serde_json::Value::Null;
        }
        let percent = |points: u64, frames: u32| ((points as f64 * 1000.0 / self.full_load as f64 / f64::from(frames)).round()) / 10.0;
        let names: Vec<&str> = self.modules.iter().map(String::as_str).chain(KINDS.iter().map(|(_, name)| *name)).collect();
        let most_expensive = |work: &[u64], frames: u32| {
            let mut list: Vec<_> = work.iter().zip(&names).filter(|(points, _)| percent(**points, frames) > 0.0).collect();
            list.sort_by_key(|(points, _)| std::cmp::Reverse(**points));
            list.iter().take(MOST_EXPENSIVE).map(|(points, name)| format!("{name}: {}", percent(**points, frames))).collect::<Vec<_>>()
        };
        json!({
            "average_percent": percent(self.work.iter().sum(), frames),
            "heaviest_percent": percent(self.heaviest.0.iter().sum(), 1),
            "heaviest_frame": self.heaviest.1,
            "frames_over_100": self.over.0,
            "seconds_lost": self.seconds_lost(),
            "average": most_expensive(&self.work, frames),
            "heaviest": most_expensive(&self.heaviest.0, 1),
            "note": "percents of what a small computer can do in one frame; the same on every machine. What is above 100 slows the game down until lighter frames pay it back",
        })
    }

    fn end_still(&mut self, frame: u32) {
        if (frame - self.still_since) * self.usual_turns() >= STILL {
            self.still.push((self.still_since, frame - 1));
        }
    }

    fn shot_path(&self, frame: u32) -> PathBuf {
        self.folder.join(format!("frame-{frame:05}.png"))
    }

    /// All the pictures in one, with their frame number above.
    fn sheet(&self) -> Result<Option<PathBuf>, Box<dyn Error>> {
        if self.shots.len() < 2 {
            return Ok(None);
        }
        let columns = COLUMNS.min(self.shots.len());
        let rows = self.shots.len().div_ceil(columns);
        let (width, height) = (columns * (WIDTH + 4), rows * (HEIGHT + LABEL));
        let mut sheet = [40, 40, 48, 255].repeat(width * height);
        for (index, (frame, rgba)) in self.shots.iter().enumerate() {
            let (left, top) = ((index % columns) * (WIDTH + 4), (index / columns) * (HEIGHT + LABEL));
            for (row, line) in rgba.chunks(WIDTH * 4).enumerate() {
                let at = ((top + LABEL + row) * width + left) * 4;
                sheet[at..at + line.len()].copy_from_slice(line);
            }
            for (position, character) in format!("FRAME {frame}").chars().enumerate() {
                let glyph = font::glyph(character).unwrap_or(font::MISSING);
                for (y, bits) in glyph.into_iter().skip(font::ABOVE).enumerate() {
                    for x in (0..font::WIDTH).filter(|x| bits & (0b100 >> x) != 0) {
                        // Twice the size of the console font.
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let at = ((top + 2 + y * 2 + dy) * width + left + 2 + (position * font::ADVANCE + x) * 2 + dx) * 4;
                            sheet[at..at + 4].fill(255);
                        }
                    }
                }
            }
        }
        let path = self.folder.join("sheet.png");
        write_png(&path, &sheet, width, height)?;
        Ok(Some(path))
    }

    pub fn json(&mut self, messages: &[(u32, String)], error: Option<String>, save: Option<&[u8]>) -> Result<String, Box<dyn Error>> {
        self.end_still(self.last + 1);
        let frames = self.first.map_or(0, |first| self.last + 1 - first);
        let average = self.total.as_secs_f64() * 1000.0 / f64::from(frames.max(1));
        let (warnings, log): (Vec<_>, Vec<_>) = messages.iter().partition(|(_, text)| text.starts_with("warning: "));
        let mut warnings: Vec<String> =
            warnings.iter().map(|(frame, text)| format!("{}, first at frame {frame}", &text["warning: ".len()..])).collect();
        // The same mistake may be told again after going back in time.
        let mut seen = std::collections::HashSet::new();
        warnings.retain(|w| seen.insert(w.rsplit_once(", first at").map_or(w.clone(), |(text, _)| text.to_owned())));
        if log.len() > MAX_MESSAGES {
            warnings.push(format!("log: only the first {MAX_MESSAGES} of {} messages are in this report, out/reports/log.txt has them all", log.len()));
        }
        let report = self.sound.text();
        warnings.extend(report.lines().filter_map(|l| l.strip_prefix("WARNING ")).map(|l| format!("sound {l}")));
        warnings.extend(self.still.iter().map(|(from, to)| format!("the picture does not change from frame {from} to {to}")));
        let load = self.load(frames.max(1));
        // A short wait is often a loading: the report gives it anyway.
        let turns = frames * self.usual_turns() + self.waits.0;
        if self.waits.0 * 100 > turns {
            warnings.push(format!(
                "too heavy: the game slows down and loses {} seconds out of {:.0}, first at frame {}, the heaviest is frame {} with a load of {} percent",
                self.seconds_lost(),
                f64::from(turns) / f64::from(TURNS_PER_SECOND),
                self.waits.1,
                self.heaviest.1,
                load["heaviest_percent"]
            ));
        }
        let skipped: Vec<_> = self.wanted.iter().filter(|f| !self.shots.iter().any(|(s, _)| s == *f)).collect();
        if !skipped.is_empty() {
            warnings.push(format!("no picture for frames {skipped:?}: the run ended before"));
        }
        let round = |v: f64| (v * 1000.0).round() / 1000.0;
        // 3 rather than 3.0.
        let number = |v: f64| if v.fract() == 0.0 && v.abs() < 1e15 { json!(v as i64) } else { json!(round(v)) };
        let watched: BTreeMap<_, _> = self
            .values
            .iter()
            .map(|(name, v)| {
                let step = v.changes.len().div_ceil(MAX_CHANGES).max(1);
                let listed: Vec<_> = v.changes.iter().step_by(step).map(|(f, x)| format!("{f}={}", round(*x))).collect();
                (name, json!({
                    "first": number(v.first), "last": number(v.last), "min": number(v.least), "max": number(v.most),
                    "changes": v.changes.len(), "timeline": listed.join(" "), "timeline_is_complete": step == 1,
                }))
            })
            .collect();
        let sheet = self.sheet()?;
        let result = json!({
            "ok": error.is_none(),
            "step": "run",
            "error": error,
            "frames": frames,
            "warnings": warnings,
            "log": log.iter().take(MAX_MESSAGES).map(|(frame, text)| format!("frame {frame}: {text}")).collect::<Vec<_>>(),
            "watched": watched,
            "shots": self.shots.iter().map(|(frame, _)| slashes(&self.shot_path(*frame))).collect::<Vec<_>>(),
            "sheet": sheet.as_deref().map(slashes),
            // The beginning is enough to see what the game keeps.
            "save": save.map(|s| json!({ "bytes": s.len(), "start": String::from_utf8_lossy(s).chars().take(300).collect::<String>() })),
            "sprites": { "most": self.sprites.0, "frame": self.sprites.1 },
            "sound": {
                "peak_percent": self.sound.peak_percent().round(),
                "played": report.lines().filter_map(|l| l.strip_prefix("played ")).collect::<Vec<_>>(),
            },
            "load": load,
            "speed": {
                "average_ms": round(average),
                "slowest_ms": round(self.slowest.0.as_secs_f64() * 1000.0),
                "slowest_frame": self.slowest.1,
            },
        });
        Ok(format!("{result:#}\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_lists_take_numbers_and_ranges() {
        assert_eq!(frame_list("120, 60,200-260/20"), Ok(vec![60, 120, 200, 220, 240, 260]));
        assert!(frame_list("a").is_err() && frame_list("1-").is_err() && frame_list("0-100").is_err());
    }
}
