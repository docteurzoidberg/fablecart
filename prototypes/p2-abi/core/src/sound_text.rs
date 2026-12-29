//! Text that describes sounds and music.
//!
//! ```text
//! echo delay=250 feedback=40 volume=50
//! sound lead wave=square duty=25 attack=5 decay=80 sustain=60 release=100
//! sound kick sample=0
//! sound coin wave=square notes=B5,E6 step=70 length=300
//!
//! song theme tempo=132
//! lead: C4 - E4 . G4 - - - | A4 ...
//! kick: x . . . x . . .
//! ```
//!
//! A song line is made of steps, four per beat unless the song says otherwise:
//! a note (`C4`, `F#3`, `Bb2`), `x` for the usual note of the sound, `-` to hold,
//! `.` for silence, and `!` after a note to make it louder. `|` separates bars.

use std::collections::HashSet;

/// Pitches are in 1/256 of a semitone. 60 semitones is C4, as in MIDI.
pub const SEMITONE: i64 = 256;

#[derive(Clone, Debug, PartialEq)]
pub enum Wave {
    /// High part of the period, in percent.
    Square(i64),
    Triangle,
    Saw,
    Sine,
    Noise,
    Drawn([i32; 32]),
    Sample(usize),
}

#[derive(Clone, Debug)]
pub struct Instrument {
    pub name: String,
    pub wave: Wave,
    pub volume: i64,
    pub pan: i64,
    pub attack: i64,
    pub decay: i64,
    pub sustain: i64,
    pub release: i64,
    /// Semitones per second.
    pub slide: i64,
    /// Hundredths of a semitone.
    pub vibrato: i64,
    /// Waves of vibrato per second.
    pub speed: i64,
    pub echo: i64,
    pub priority: i64,
    /// Pitches played one after the other, `step` milliseconds each.
    pub notes: Vec<i64>,
    pub step: i64,
    /// Milliseconds before the release. 0 lasts until the sound is stopped.
    pub length: i64,
    pub looped: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Hold,
    Rest,
    /// Pitch, or nothing for the usual one, and whether it is louder.
    Note(Option<i64>, bool),
}

#[derive(Clone, Debug)]
pub struct Track {
    pub label: String,
    pub instrument: usize,
    pub cells: Vec<Cell>,
}

#[derive(Clone, Debug)]
pub struct Song {
    pub name: String,
    pub tempo: i64,
    pub steps: i64,
    pub tracks: Vec<Track>,
    pub length: usize,
}

#[derive(Clone, Default, Debug)]
pub struct Bank {
    pub instruments: Vec<Instrument>,
    pub songs: Vec<Song>,
    /// Delay in milliseconds, feedback and volume in percent.
    pub echo: (i64, i64, i64),
}

pub fn parse(text: &str) -> Result<Bank, String> {
    let mut bank = Bank { echo: (250, 35, 50), ..Default::default() };
    let mut beats = 4;
    for (index, line) in text.lines().enumerate() {
        let error = |message: String| format!("line {}: {message}", index + 1);
        let line = without_comment(line).trim();
        let Some(word) = line.split_whitespace().next() else { continue };
        let settings = || line.split_whitespace().skip(2);
        match word {
            "sound" => {
                let instrument = parse_sound(line).map_err(error)?;
                if bank.instruments.iter().any(|i| i.name == instrument.name) {
                    return Err(error(format!("\"{}\" is defined twice", instrument.name)));
                }
                bank.instruments.push(instrument);
            }
            "echo" => {
                for setting in line.split_whitespace().skip(1) {
                    let (key, value) = key_value(setting).map_err(error)?;
                    match key {
                        "delay" => bank.echo.0 = number(key, value, 10, 500).map_err(error)?,
                        "feedback" => bank.echo.1 = number(key, value, 0, 90).map_err(error)?,
                        "volume" => bank.echo.2 = number(key, value, 0, 100).map_err(error)?,
                        _ => return Err(error(format!("unknown echo setting \"{key}\": use delay, feedback or volume"))),
                    }
                }
            }
            "song" => {
                let name = line.split_whitespace().nth(1).filter(|n| !n.contains('=')).ok_or_else(|| error("a song needs a name".into()))?;
                let mut song = Song { name: name.into(), tempo: 120, steps: 4, tracks: vec![], length: 0 };
                beats = 4;
                for setting in settings() {
                    let (key, value) = key_value(setting).map_err(error)?;
                    match key {
                        "tempo" => song.tempo = number(key, value, 30, 300).map_err(error)?,
                        "steps" => song.steps = number(key, value, 1, 12).map_err(error)?,
                        "beats" => beats = number(key, value, 1, 12).map_err(error)?,
                        _ => return Err(error(format!("unknown song setting \"{key}\": use tempo, steps or beats"))),
                    }
                }
                if bank.songs.iter().any(|s| s.name == song.name) {
                    return Err(error(format!("song \"{name}\" is defined twice")));
                }
                bank.songs.push(song);
            }
            _ => {
                let (label, cells) = line.split_once(':').ok_or_else(|| {
                    error(format!("\"{word}\" is not understood: a line starts with sound, echo, song, or with \"NAME:\" in a song"))
                })?;
                let label = label.trim();
                let song = bank.songs.last_mut().ok_or_else(|| error("notes must come after a \"song\" line".into()))?;
                let cells = parse_cells(cells, (beats * song.steps) as usize).map_err(error)?;
                if let Some(track) = song.tracks.iter_mut().find(|t| t.label == label) {
                    track.cells.extend(cells);
                    continue;
                }
                // "lead#2" is a second track that plays the sound "lead".
                let name = label.split('#').next().unwrap_or(label);
                let instrument = bank.instruments.iter().position(|i| i.name == name).ok_or_else(|| {
                    error(format!("no sound is named \"{name}\", known sounds: {}", names(&bank.instruments)))
                })?;
                song.tracks.push(Track { label: label.into(), instrument, cells });
            }
        }
    }
    for song in &mut bank.songs {
        song.length = song.tracks.iter().map(|t| t.cells.len()).max().unwrap_or(0);
        if song.length == 0 {
            return Err(format!("song \"{}\" has no notes", song.name));
        }
        // A short track repeats, as long as it falls right.
        if let Some(track) = song.tracks.iter().find(|t| t.cells.is_empty() || song.length % t.cells.len() != 0) {
            return Err(format!(
                "song \"{}\": track \"{}\" has {} steps, which do not fit in the {} steps of the longest track",
                song.name, track.label, track.cells.len(), song.length
            ));
        }
    }
    Ok(bank)
}

pub fn names(instruments: &[Instrument]) -> String {
    if instruments.is_empty() {
        return "none".into();
    }
    instruments.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join(", ")
}

/// A comment starts with `#` at the beginning of a word: `C#4` is a note.
fn without_comment(line: &str) -> &str {
    let mut previous = ' ';
    for (position, letter) in line.char_indices() {
        if letter == '#' && previous.is_whitespace() {
            return &line[..position];
        }
        previous = letter;
    }
    line
}

/// The description of the sounds, without what only helps its author.
pub fn without_comments(text: &str) -> String {
    let lines = text.lines().map(|line| without_comment(line).trim()).filter(|line| !line.is_empty());
    lines.collect::<Vec<_>>().join("\n")
}

fn key_value(setting: &str) -> Result<(&str, &str), String> {
    setting.split_once('=').ok_or_else(|| format!("expected key=value, got \"{setting}\""))
}

fn number(key: &str, value: &str, low: i64, high: i64) -> Result<i64, String> {
    let error = || format!("{key} must be a whole number from {low} to {high}, got \"{value}\"");
    value.parse().ok().filter(|v| (low..=high).contains(v)).ok_or_else(error)
}

fn parse_sound(line: &str) -> Result<Instrument, String> {
    let mut words = line.split_whitespace().skip(1);
    let name = words.next().filter(|n| !n.contains(['=', '#', ':'])).ok_or("a sound needs a name, without = # or :")?;
    let mut sound = Instrument {
        name: name.into(), wave: Wave::Square(50), volume: 70, pan: 0, attack: 2, decay: 100, sustain: 60, release: 60,
        slide: 0, vibrato: 0, speed: 6, echo: 0, priority: 5, notes: vec![60 * SEMITONE], step: 60, length: 100, looped: false,
    };
    let mut duty = None;
    let mut seen = HashSet::new();
    for setting in words {
        let (key, value) = key_value(setting)?;
        if !seen.insert(key) {
            return Err(format!("{key} is given twice"));
        }
        match key {
            "wave" => {
                sound.wave = match value {
                    "square" => Wave::Square(50),
                    "triangle" => Wave::Triangle,
                    "saw" => Wave::Saw,
                    "sine" => Wave::Sine,
                    "noise" => Wave::Noise,
                    _ => return Err(format!("unknown wave \"{value}\": use square, triangle, saw, sine, noise, or shape=")),
                }
            }
            "shape" => {
                let digits: Option<Vec<i32>> = value.chars().map(|c| c.to_digit(16).map(|d| (d as i32 * 2 - 15) * 32767 / 15)).collect();
                let shape = digits.and_then(|d| <[i32; 32]>::try_from(d).ok());
                sound.wave = Wave::Drawn(shape.ok_or("shape needs 32 digits from 0 (low) to f (high)")?);
            }
            "sample" => {
                sound.wave = Wave::Sample(number(key, value, 0, super::MAX_SAMPLES as i64 - 1)? as usize);
                sound.sustain = 100;
                sound.length = 60_000;
            }
            "duty" => duty = Some(number(key, value, 1, 99)?),
            "volume" => sound.volume = number(key, value, 0, 100)?,
            "pan" => sound.pan = number(key, value, -100, 100)?,
            "attack" => sound.attack = number(key, value, 0, 10_000)?,
            "decay" => sound.decay = number(key, value, 0, 10_000)?,
            "sustain" => sound.sustain = number(key, value, 0, 100)?,
            "release" => sound.release = number(key, value, 0, 10_000)?,
            "slide" => sound.slide = number(key, value, -1000, 1000)?,
            "vibrato" => sound.vibrato = number(key, value, 0, 1200)?,
            "speed" => sound.speed = number(key, value, 1, 50)?,
            "echo" => sound.echo = number(key, value, 0, 100)?,
            "priority" => sound.priority = number(key, value, 0, 9)?,
            "step" => sound.step = number(key, value, 5, 5_000)?,
            "length" if value == "hold" => sound.length = 0,
            "length" => sound.length = number(key, value, 1, 60_000)?,
            "loop" => {
                sound.looped = match value {
                    "yes" => true,
                    "no" => false,
                    _ => return Err("loop must be yes or no".into()),
                }
            }
            "note" | "notes" => {
                let notes: Result<_, _> = value.split(',').map(|n| parse_note(n).ok_or_else(|| bad_note(n))).collect();
                sound.notes = notes?;
            }
            _ => {
                return Err(format!(
                    "unknown setting \"{key}\": use wave, shape, sample, duty, volume, pan, attack, decay, sustain, release, \
                     slide, vibrato, speed, echo, priority, note, notes, step, length or loop"
                ));
            }
        }
    }
    if let Some(duty) = duty {
        match &mut sound.wave {
            Wave::Square(value) => *value = duty,
            _ => return Err("duty only exists for wave=square".into()),
        }
    }
    Ok(sound)
}

fn bad_note(text: &str) -> String {
    format!("\"{text}\" is not a note: write C4, F#3 or Bb2, from C0 to B9")
}

/// Pitch of `C4`, `F#3` or `Bb2`.
pub fn parse_note(text: &str) -> Option<i64> {
    let mut letters = text.chars();
    let step = match letters.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = letters.as_str();
    let (shift, octave) = match rest.strip_prefix('#') {
        Some(rest) => (1, rest),
        None => rest.strip_prefix('b').map_or((0, rest), |rest| (-1, rest)),
    };
    let octave: i64 = octave.parse().ok().filter(|_| octave.len() == 1)?;
    Some(((octave + 1) * 12 + step + shift) * SEMITONE)
}

pub fn note_name(pitch: i64) -> String {
    let semitone = (pitch + SEMITONE / 2).div_euclid(SEMITONE);
    let name = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][semitone.rem_euclid(12) as usize];
    format!("{name}{}", semitone.div_euclid(12) - 1)
}

fn parse_cells(text: &str, bar: usize) -> Result<Vec<Cell>, String> {
    let mut cells = Vec::new();
    let bars: Vec<&str> = text.split('|').filter(|b| !b.trim().is_empty()).collect();
    for (index, content) in bars.iter().enumerate() {
        let before = cells.len();
        for word in content.split_whitespace() {
            let (note, loud) = word.strip_suffix('!').map_or((word, false), |note| (note, true));
            cells.push(match note {
                "-" if !loud => Cell::Hold,
                "." if !loud => Cell::Rest,
                "x" | "X" => Cell::Note(None, loud),
                _ => Cell::Note(Some(parse_note(note).ok_or_else(|| bad_note(word) + ", x, - or .")?), loud),
            });
        }
        let count = cells.len() - before;
        if text.contains('|') && count != bar {
            return Err(format!("bar {} has {count} steps instead of {bar}", index + 1));
        }
    }
    Ok(cells)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bank_is_read_with_comments_sharps_and_repeats() {
        let bank = parse(
            "# title\necho delay=100\nsound lead wave=square duty=25 # thin\nsound kick wave=noise note=C2\n\
             song a tempo=90 steps=2\nlead: C#4 - . Bb3! | x x x x x x x x\nkick: x . . .\n",
        );
        assert_eq!(bank.err().unwrap(), "line 6: bar 1 has 4 steps instead of 8");
        let bank = parse("sound lead duty=25\nsong a\nlead: C#4 - . Bb3!\nlead: x x x x\nlead#2: C4 .").unwrap();
        let tracks = &bank.songs[0].tracks;
        assert_eq!(tracks[0].cells[..4], [Cell::Note(Some(61 * 256), false), Cell::Hold, Cell::Rest, Cell::Note(Some(58 * 256), true)]);
        assert_eq!((tracks.len(), tracks[0].cells.len(), bank.songs[0].length), (2, 8, 8));
        assert_eq!((note_name(61 * 256), parse_note("A4"), parse_note("H4"), parse_note("C44")), ("C#4".into(), Some(69 * 256), None, None));
    }

    #[test]
    fn errors_name_the_line_and_the_choices() {
        for (text, expected) in [
            ("sound a wave=sqare", "line 1: unknown wave \"sqare\": use square"),
            ("\nsound a volume=200", "line 2: volume must be a whole number from 0 to 100, got \"200\""),
            ("sound a\nsong s\nb: C4", "line 3: no sound is named \"b\", known sounds: a"),
            ("sound a\nsong s\na: C4 H2", "line 3: \"H2\" is not a note"),
            ("sound a\nsong s\na: C4 . .\na#2: C4 .", "song \"s\": track \"a#2\" has 2 steps"),
            ("lead: C4", "line 1: notes must come after a \"song\" line"),
            ("sound a wave=saw duty=20", "line 1: duty only exists"),
            ("play a", "line 1: \"play\" is not understood"),
            ("song s", "song \"s\" has no notes"),
        ] {
            let error = parse(text).err().unwrap();
            assert!(error.contains(expected), "{error}");
        }
    }
}
