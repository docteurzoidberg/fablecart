//! Plays a cartridge without a window. `fablecart run` gives it a few options; `fablecart run FILE.wasm` gives it all of them.
//!
//! fablecart run CART.wasm [--frames N] [--inputs FILE] [--hashes FILE] [--picture-hashes FILE] [--png FILE]
//! [--save-at N --save FILE] [--load FILE] [--rewind-to N] [--history]
//! [--wav FILE] [--sound-report FILE] [--json FILE] [--log FILE] [--shots LIST --shots-dir DIR]
//! [--start-save FILE] [--end-save FILE] [--language NAME] [--points FILE] [--turns FILE] [--times FILE] [--uncounted]
//!
//! --frames is the number of the last frame, also after --load.
//! --hashes covers the screen, the palette and the sound. --picture-hashes only covers what the player sees: two games
//! that number their colors in another way can have the same ones.
//! --rewind-to saves at frame N, plays to the end, goes back and checks the replay.
//! --wav writes the sound, --sound-report tells what was played and what went wrong.
//! --shots writes one PNG per frame of the list, such as 60,120,200-260/20, and a sheet with all of them.
//! --json writes everything an agent wants to know about the run, even when the cartridge fails.
//! --start-save gives the game what it kept for its player, --end-save writes what it keeps at the end.
//! --language is the one of the player, among those of the game; it goes before the one of --inputs.
//! --log writes every message of the game, one per line, with its frame.
//! --points writes the work of each frame, in points: it is the same on every machine. --turns writes how long each frame lasts,
//! in turns of the console, 60 a second: more than one when the work is above the limit.
//! --times writes how long each frame took, in microseconds.
//! --uncounted does not count it, to measure what counting costs.
//! --history measures what keeping every frame in memory would cost.

use crate::{run_report::{self, RunReport, frame_list}, sound_report::SoundReport};
use console_core::{HEIGHT, InputScript, WIDTH, state};
use native::machine::Machine;
use std::{error::Error, fs, time::{Duration, Instant}};

pub struct Options {
    cart: String,
    frames: u32,
    inputs: Option<String>,
    hashes: Option<String>,
    picture_hashes: Option<String>,
    png: Option<String>,
    save: Option<String>,
    save_at: Option<u32>,
    load: Option<String>,
    rewind_to: Option<u32>,
    history: bool,
    wav: Option<String>,
    sound_report: Option<String>,
    json: Option<String>,
    log: Option<String>,
    shots: Vec<u32>,
    shots_dir: String,
    start_save: Option<String>,
    language: Option<String>,
    end_save: Option<String>,
    points: Option<String>,
    turns: Option<String>,
    times: Option<String>,
    counted: bool,
}

fn number(option: &str, value: String) -> Result<u32, String> {
    value.parse().map_err(|_| format!("{option} needs a number"))
}

/// Reads the options of a command line. The cartridge is the only word that is not one.
pub fn parse(list: &[String]) -> Result<Options, String> {
    let mut args = Options {
        cart: String::new(), frames: 600, inputs: None, hashes: None, picture_hashes: None, png: None,
        save: None, save_at: None, load: None, rewind_to: None, history: false, wav: None, sound_report: None,
        json: None, log: None, shots: Vec::new(), shots_dir: ".".into(), start_save: None, language: None, end_save: None,
        points: None, turns: None, times: None, counted: true,
    };
    let mut list = list.iter().cloned();
    while let Some(arg) = list.next() {
        let mut value = || list.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--frames" => args.frames = number(&arg, value()?)?,
            "--save-at" => args.save_at = Some(number(&arg, value()?)?),
            "--rewind-to" => args.rewind_to = Some(number(&arg, value()?)?),
            "--save" => args.save = Some(value()?),
            "--load" => args.load = Some(value()?),
            "--history" => args.history = true,
            "--points" => args.points = Some(value()?),
            "--turns" => args.turns = Some(value()?),
            "--times" => args.times = Some(value()?),
            "--uncounted" => args.counted = false,
            "--inputs" => args.inputs = Some(value()?),
            "--hashes" => args.hashes = Some(value()?),
            "--picture-hashes" => args.picture_hashes = Some(value()?),
            "--json" => args.json = Some(value()?),
            "--log" => args.log = Some(value()?),
            "--shots" => args.shots = frame_list(&value()?)?,
            "--shots-dir" => args.shots_dir = value()?,
            "--start-save" => args.start_save = Some(value()?),
            "--language" => args.language = Some(value()?),
            "--end-save" => args.end_save = Some(value()?),
            "--wav" => args.wav = Some(value()?),
            "--sound-report" => args.sound_report = Some(value()?),
            "--png" => args.png = Some(value()?),
            _ if arg.starts_with("--") => return Err(format!("unknown option {arg}")),
            _ => args.cart = arg,
        }
    }
    if args.cart.is_empty() { Err("missing cartridge path".into()) } else { Ok(args) }
}

/// Cost of keeping every frame: memory pages that changed since the previous one.
#[derive(Default)]
struct History {
    previous: Vec<u8>,
    changed: usize,
    frames: u32,
    time: Duration,
}

impl History {
    fn record(&mut self, memory: &[u8]) {
        let started = Instant::now();
        let known = self.previous.len();
        self.previous.resize(memory.len(), 0);
        for (old, new) in self.previous.chunks_mut(state::PAGE).zip(memory.chunks(state::PAGE)) {
            if old != new {
                old.copy_from_slice(new);
                self.changed += usize::from(known > 0);
            }
        }
        self.time += started.elapsed();
        self.frames += 1;
    }
}

/// Plays, writes the files that the options ask for, and tells what happened in `notes`, one line each.
pub fn run(args: &Options, notes: &mut Vec<String>) -> Result<(), Box<dyn Error>> {
    let script = match &args.inputs {
        Some(path) => InputScript::parse(&fs::read_to_string(path)?)?,
        None => InputScript::default(),
    };
    let mut report = RunReport::new(&args.shots, &args.shots_dir);
    let mut machine = Machine::new(&fs::read(&args.cart)?, args.counted)?;
    report.modules = machine.modules.iter().map(|m| if m.name.is_empty() { "code of the game".into() } else { format!("library {}", m.name) }).collect();
    let save = args.start_save.as_ref().map(|path| fs::read(path).map_err(|e| format!("{path}: {e}"))).transpose()?;
    if let Some(save) = save.as_ref().or(script.save.as_ref()) {
        machine.live.store.data_mut().console.insert_save(save);
    }
    let language = args.language.as_ref().or(script.language.as_ref());
    let console = &mut machine.live.store.data_mut().console;
    let found = console.insert_language(language.map_or("", String::as_str));
    if let Some(wanted) = args.language.as_ref().filter(|_| !found) {
        return Err(format!("--language {wanted}: the game does not have it, see the line languages= of its cart.txt").into());
    }
    console.insert_seed(script.seed);
    machine.insert_devices(script.devices(0));
    let result = play(args, &script, &mut machine, &mut report, notes);
    notes.splice(0..0, machine.messages.iter().map(|(_, text)| text.clone()));
    if let Some(path) = &args.log {
        fs::write(path, machine.messages.iter().map(|(frame, text)| format!("frame {frame}: {text}\n")).collect::<String>())?;
    }
    if let Some(path) = &args.json {
        let error = result.as_ref().err().map(|e| e.to_string());
        fs::write(path, report.json(&machine.messages, error, machine.console().saved())?)?;
    }
    if let (Some(path), Some(save)) = (&args.end_save, machine.console().saved()) {
        fs::write(path, save)?;
    }
    result
}

fn play(args: &Options, script: &InputScript, machine: &mut Machine, report: &mut RunReport, notes: &mut Vec<String>) -> Result<(), Box<dyn Error>> {
    machine.init()?;
    if let Some(path) = &args.load {
        machine.load(&fs::read(path)?)?;
    }
    let first = machine.console().frame() as u32;
    let mut hashes = Vec::new();
    let mut points = Vec::new();
    let mut times = Vec::new();
    let mut turns = Vec::new();
    let mut pictures = Vec::new();
    let mut slowest = Duration::ZERO;
    let mut rewind = None;
    report.sound = SoundReport::new(first);
    report.full_load = machine.console().full_load();
    let mut history = args.history.then(History::default);
    let started = Instant::now();
    for frame in first..args.frames {
        if args.save_at == Some(frame) {
            let path = args.save.as_ref().ok_or("--save-at needs --save FILE")?;
            fs::write(path, machine.save())?;
        }
        if args.rewind_to == Some(frame) {
            let begin = Instant::now();
            let file = machine.save();
            notes.push(format!("saved frame {frame}: {} bytes in {:?}", file.len(), begin.elapsed()));
            rewind = Some((file, hashes.len()));
        }
        let begin = Instant::now();
        machine.frame(script)?;
        let spent = begin.elapsed();
        slowest = slowest.max(spent);
        points.push(machine.spent.total());
        times.push(spent);
        report.record_work(frame, &machine.spent);
        report.record(frame, spent, &mut machine.live.store.data_mut().console)?;
        hashes.push(machine.console().frame_hash());
        if args.picture_hashes.is_some() {
            pictures.push(console_core::fnv(run_report::picture(machine.console()).into_iter()));
        }
        if let Some(history) = &mut history {
            let memories: Vec<_> = machine.live.parts.iter().map(|(m, _)| m.data(&machine.live.store)).collect();
            history.record(&memories.concat());
        }
        let waiting = machine.console().waiting();
        report.record_waits(frame, waiting);
        turns.push(waiting + 1);
        for _ in 0..waiting {
            let console = &mut machine.live.store.data_mut().console;
            console.wait();
            report.sound.record_wait(&mut console.sound);
        }
    }
    notes.push(format!("{} frames in {:?}, slowest update {slowest:?}", hashes.len(), started.elapsed()));
    if let Some(history) = &history {
        let kilobytes = (history.changed * state::PAGE) as f64 / 1024.0 / f64::from(history.frames);
        notes.push(format!(
            "history: {kilobytes:.1} KB per frame, {:?} per frame, {} KB of memory",
            history.time / history.frames, history.previous.len() / 1024
        ));
    }
    if let Some((file, position)) = rewind {
        let begin = Instant::now();
        machine.load(&file)?;
        notes.push(format!("restored in {:?}", begin.elapsed()));
        for expected in &hashes[position..] {
            let frame = machine.console().frame();
            machine.frame(script)?;
            let same = machine.console().frame_hash() == *expected;
            while machine.console().waiting() > 0 {
                machine.live.store.data_mut().console.wait();
            }
            if !same {
                return Err(format!("the replay differs at frame {frame}").into());
            }
        }
        notes.push(format!("replayed {} identical frames", hashes.len() - position));
    }
    if let Some(path) = &args.points {
        fs::write(path, points.iter().map(|p| format!("{p}\n")).collect::<String>())?;
    }
    if let Some(path) = &args.turns {
        fs::write(path, turns.iter().map(|t| format!("{t}\n")).collect::<String>())?;
    }
    if let Some(path) = &args.times {
        fs::write(path, times.iter().map(|t| format!("{:.1}\n", t.as_secs_f64() * 1e6)).collect::<String>())?;
    }
    if let Some(path) = &args.wav {
        fs::write(path, report.sound.wav())?;
    }
    if let Some(path) = &args.sound_report {
        fs::write(path, report.sound.text())?;
    }
    for (path, list) in [(&args.hashes, &hashes), (&args.picture_hashes, &pictures)] {
        if let Some(path) = path {
            fs::write(path, list.iter().map(|h| format!("{h:016x}\n")).collect::<String>())?;
        }
    }
    if let Some(path) = &args.png {
        run_report::write_png(path.as_ref(), &run_report::picture(machine.console()), WIDTH, HEIGHT)?;
    }
    Ok(())
}
