//! Trial: plays a cartridge in a window, without a browser.
//!
//! fablecart-window CART.wasm [--window] [--saves DIR] [--inputs FILE] [--frames N] [--report FILE] [--pictures N] [--mute] [--uncounted]
//!
//! It fills the screen, or stays in a window with --window. F11 changes, Escape leaves, as well as START and SELECT held for a second.
//! --saves keeps what each game saves in this folder: without it, nothing is kept.
//! --inputs plays a recording at normal speed, --frames stops after N frames, --report writes measures of every frame.
//! --pictures shows N pictures a second at most, to save the battery: the game keeps its speed.
//! --mute plays silence: the sound card still gives its rhythm.
//!
//! Throwaway: no isolation, no mouse, and no menu.

mod inputs;
mod pace;
mod sdl;
mod speaker;

use console_core::{HEIGHT, InputScript, TURNS_PER_SECOND, WIDTH, card, resources};
use headless::machine::Machine;
use pace::Pace;
use sdl::Sdl;
use speaker::Speaker;
use std::{error::Error, fs, path::{Path, PathBuf}, time::{Duration, Instant}};

const ESCAPE: i32 = 41;
const F11: i32 = 68;
const START_AND_SELECT: u64 = 0b1100_0000;
/// Frames that START and SELECT must be held to leave.
const LEAVE: u32 = 60;

struct Args {
    cart: PathBuf,
    fullscreen: bool,
    saves: Option<PathBuf>,
    inputs: Option<PathBuf>,
    frames: Option<u32>,
    report: Option<PathBuf>,
    counted: bool,
    mute: bool,
    /// Turns of the console between two pictures.
    every: u32,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args { cart: PathBuf::new(), fullscreen: true, saves: None, inputs: None, frames: None, report: None, counted: true, mute: false, every: 1 };
    let mut list = std::env::args().skip(1);
    while let Some(arg) = list.next() {
        let mut value = || list.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--window" => args.fullscreen = false,
            "--mute" => args.mute = true,
            "--uncounted" => args.counted = false,
            "--saves" => args.saves = Some(value()?.into()),
            "--inputs" => args.inputs = Some(value()?.into()),
            "--report" => args.report = Some(value()?.into()),
            "--pictures" => {
                let pictures = value()?.parse().ok().filter(|n| (1..=TURNS_PER_SECOND).contains(n));
                args.every = TURNS_PER_SECOND / pictures.ok_or(format!("--pictures needs a number from 1 to {TURNS_PER_SECOND}"))?;
            }
            "--frames" => args.frames = Some(value()?.parse().map_err(|_| "--frames needs a number")?),
            _ if arg.starts_with("--") => return Err(format!("unknown option {arg}")),
            _ => args.cart = arg.into(),
        }
    }
    if args.cart.as_os_str().is_empty() { Err("usage: fablecart-window CART.wasm [--window] [--saves DIR]".into()) } else { Ok(args) }
}

/// Times of each frame and of each picture, in milliseconds.
#[derive(Default)]
struct Measures {
    computing: Vec<f64>,
    /// Sound that waits when a frame adds its own.
    queued: Vec<usize>,
    showing: Vec<f64>,
    waiting: Vec<f64>,
    /// When each picture was given to the screen.
    shown: Vec<f64>,
    /// Frames computed so far, for each picture.
    up_to: Vec<usize>,
}

fn milliseconds(time: Duration) -> f64 {
    (time.as_secs_f64() * 1e6).round() / 1e3
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let cart = fs::read(&args.cart).map_err(|e| format!("{}: {e}", args.cart.display()))?;
    let script = args.inputs.as_ref().map(|path| InputScript::parse(&fs::read_to_string(path)?).map_err(Box::<dyn Error>::from)).transpose()?;
    let card = card(&cart);
    let mut machine = Machine::new(&cart, args.counted)?;
    {
        // Only the reports of the other host read these lists: they would grow for ever.
        let console = &mut machine.live.store.data_mut().console;
        console.sound.events = None;
        console.watched = None;
    }
    let place = args.saves.as_ref().map(|folder| save_place(folder, &card.id, &args.cart));
    if let Some(save) = place.as_ref().and_then(|path| fs::read(path).ok()).or_else(|| script.as_ref()?.save.clone()) {
        machine.live.store.data_mut().console.insert_save(&save);
    }
    machine.init()?;

    let sdl = Sdl::open(if card.title.is_empty() { "Fablecart" } else { &card.title }, WIDTH, HEIGHT, args.fullscreen)?;
    let mut pads = sdl.pads(Vec::new(), inputs::described);
    let (mut pace, mut speaker, mut measures) = (Pace::default(), Speaker::new(), Measures::default());
    let mut rgba = vec![0; WIDTH * HEIGHT * 4];
    let (mut tapped, mut leaving) = (0, 0);
    // Turns since the last picture, and whether there is a new one to show.
    let (mut since, mut changed) = (args.every, false);
    let started = Instant::now();
    let mut last = started;
    'game: loop {
        while let Some(event) = sdl.event() {
            match event.kind {
                sdl::QUIT => break 'game,
                sdl::KEY_DOWN if event.key() == (ESCAPE, false) => break 'game,
                sdl::KEY_DOWN if event.key() == (F11, false) => sdl.toggle_fullscreen(),
                sdl::PAD_ADDED | sdl::PAD_REMOVED => pads = sdl.pads(pads, inputs::described),
                // A key can go down and up between two frames.
                sdl::KEY_DOWN => tapped |= inputs::key(event.key().0),
                _ => {}
            }
        }
        let now = Instant::now();
        let wanted = pace.frames((now - last).as_secs_f64());
        last = now;
        for _ in 0..wanted {
            since += 1;
            if machine.console().waiting() > 0 {
                machine.live.store.data_mut().console.wait();
                play_sound(&sdl, &machine, &mut speaker, args.mute);
                continue;
            }
            changed = true;
            let frame = machine.console().frame() as u32;
            if args.frames.is_some_and(|limit| frame >= limit) {
                break 'game;
            }
            let begin = Instant::now();
            match &script {
                Some(script) => machine.compute(script.buttons(frame), script.mouse(frame))?,
                None => {
                    let held = inputs::held(&sdl, &pads, card.players as usize) | tapped;
                    leaving = if held & START_AND_SELECT == START_AND_SELECT { leaving + 1 } else { 0 };
                    machine.compute(held, Default::default())?;
                    tapped = 0;
                }
            }
            if args.report.is_some() {
                measures.computing.push(milliseconds(begin.elapsed()));
            }
            machine.messages.clear();
            if sdl.has_sound() {
                let waiting = play_sound(&sdl, &machine, &mut speaker, args.mute);
                if args.report.is_some() {
                    measures.queued.push(waiting);
                }
            }
            if let (Some(place), Some(save)) = (&place, machine.live.store.data_mut().console.new_save()) {
                keep(place, save).unwrap_or_else(|e| eprintln!("{}: {e}", place.display()));
            }
        }
        if leaving > LEAVE {
            break;
        }
        if wanted == 0 {
            std::thread::sleep(Duration::from_secs_f64(pace.wait().clamp(0.0, 0.002)));
            continue;
        }
        let begin = Instant::now();
        // Only pictures that are shown are built. The others still wait for the screen: it gives the rhythm.
        if changed && since >= args.every {
            (since, changed) = (0, false);
            let console = &mut machine.live.store.data_mut().console;
            console.draw_picture();
            console.write_rgba(&mut rgba);
        }
        sdl.show(&rgba);
        let drawn = Instant::now();
        sdl.present();
        if args.report.is_some() {
            measures.showing.push(milliseconds(drawn - begin));
            measures.waiting.push(milliseconds(drawn.elapsed()));
            measures.shown.push(milliseconds(started.elapsed()));
            measures.up_to.push(measures.computing.len());
        }
    }
    if let Some(path) = &args.report {
        let about = sdl.describe();
        let report = serde_json::json!({
            "computer": { "video": about.video, "renderer": about.renderer, "vsync": about.vsync, "screen": about.size, "rate": about.rate, "sound": about.audio },
            "follows_screen": pace.follows_screen, "seconds": started.elapsed().as_secs_f64(),
            "sound": { "gaps": speaker.gaps, "dropped": speaker.dropped, "waiting_ms": speaker.average() / 48.0 },
            "queued": measures.queued, "times": measures.computing, "shows": measures.showing, "waits": measures.waiting, "shown": measures.shown, "up_to": measures.up_to,
        });
        fs::write(path, report.to_string())?;
    }
    Ok(())
}

/// Gives the sound of this turn to the sound card. Returns what still waited there.
fn play_sound(sdl: &Sdl, machine: &Machine, speaker: &mut Speaker, mute: bool) -> usize {
    if !sdl.has_sound() {
        return 0;
    }
    let waiting = sdl.waiting();
    let mut samples = speaker.block(machine.console().sound.output(), waiting);
    if mute {
        samples.fill(0);
    }
    sdl.play(&samples);
    waiting
}

/// The card of the game, or that of a game without one.
fn card(cart: &[u8]) -> card::Card {
    let files = resources(cart);
    let text = files.get(card::CARD).and_then(|bytes| std::str::from_utf8(bytes).ok()).unwrap_or_default();
    card::parse(text).unwrap_or_else(|_| card::Card { players: 1, ..Default::default() })
}

/// The id of a game belongs to it, whatever the name of its file.
fn save_place(folder: &Path, id: &str, cart: &Path) -> PathBuf {
    let safe = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    let name = if safe { id.to_owned() } else { cart.file_stem().unwrap_or_default().to_string_lossy().into_owned() };
    folder.join(format!("{name}.save"))
}

/// Never leaves half a save behind.
fn keep(place: &Path, save: &[u8]) -> std::io::Result<()> {
    fs::create_dir_all(place.parent().unwrap_or(Path::new(".")))?;
    let next = place.with_extension("new");
    fs::write(&next, save)?;
    fs::rename(next, place)
}

fn main() {
    let result = parse_args().map_err(Into::into).and_then(|args| run(&args));
    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
