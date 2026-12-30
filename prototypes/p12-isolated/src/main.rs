//! Trial: plays a cartridge in a window, with the game in another process that has no right at all.
//!
//! fablecart-isolated CART.wasm [--window] [--saves DIR] [--inputs FILE] [--frames N] [--report FILE] [--pictures N] [--mute] [--uncounted]
//!                              [--log] [--picture FILE] [--trial crash|hang|garbage|endless|half]
//! fablecart-isolated --probe
//!
//! It fills the screen, or stays in a window with --window. F11 changes, Escape leaves, as well as START and SELECT held for a second.
//! --saves keeps what each game saves in this folder: without it, nothing is kept.
//! --inputs plays a recording at normal speed, --frames stops after N frames, --report writes measures of every frame.
//! --pictures shows N pictures a second at most, to save the battery: the game keeps its speed.
//! --mute plays silence: the sound card still gives its rhythm.
//! --picture keeps the last picture shown, as raw RGBA. --log shows what the game process writes. --trial breaks this process after a second, to see what the window does.
//! --probe says what code that escaped from the game could reach, without and with the sandbox.
//!
//! Throwaway, for Linux only: no mouse, and no menu.

mod game;
#[path = "../../p11-window/src/inputs.rs"]
mod inputs;
mod link;
#[path = "../../p11-window/src/pace.rs"]
mod pace;
mod probe;
mod sandbox;
mod sdl;
mod shared;
#[path = "../../p11-window/src/speaker.rs"]
mod speaker;
mod wire;

use console_core::{BLOCK, HEIGHT, InputScript, TURNS_PER_SECOND, WIDTH};
use link::Link;
use pace::Pace;
use sdl::{Event, Pad, Sdl};
use speaker::Speaker;
use std::{error::Error, fs, net::TcpListener, path::{Path, PathBuf}, time::{Duration, Instant}};
use wire::{Answer, PICTURE_BYTES, Request, Turn};

const ENTER: i32 = 40;
const ESCAPE: i32 = 41;
const F11: i32 = 68;
const START_AND_SELECT: u64 = 0b1100_0000;
/// Frames that START and SELECT must be held to leave.
const LEAVE: u32 = 60;
/// Pictures shown after a game that stopped, when a trial must end by itself.
const AFTER_A_STOP: u32 = 60;
const NORMAL: u8 = 255;
const DARK: u8 = 70;

#[derive(Default)]
struct Args {
    cart: PathBuf,
    window: bool,
    saves: Option<PathBuf>,
    inputs: Option<PathBuf>,
    frames: Option<u32>,
    report: Option<PathBuf>,
    picture: Option<PathBuf>,
    uncounted: bool,
    mute: bool,
    log: bool,
    trial: String,
    /// Turns of the console between two pictures.
    every: u32,
}

fn parse_args(list: &[String]) -> Result<Args, String> {
    let mut args = Args { every: 1, trial: "none".into(), ..Default::default() };
    let mut list = list.iter();
    while let Some(arg) = list.next() {
        let mut value = || list.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--window" => args.window = true,
            "--mute" => args.mute = true,
            "--uncounted" => args.uncounted = true,
            "--log" => args.log = true,
            "--saves" => args.saves = Some(value()?.into()),
            "--inputs" => args.inputs = Some(value()?.into()),
            "--report" => args.report = Some(value()?.into()),
            "--picture" => args.picture = Some(value()?.into()),
            "--trial" => args.trial = value()?.clone(),
            "--pictures" => {
                let pictures = value()?.parse().ok().filter(|n| (1..=TURNS_PER_SECOND).contains(n));
                args.every = TURNS_PER_SECOND / pictures.ok_or(format!("--pictures needs a number from 1 to {TURNS_PER_SECOND}"))?;
            }
            "--frames" => args.frames = Some(value()?.parse().map_err(|_| "--frames needs a number")?),
            _ if arg.starts_with("--") => return Err(format!("unknown option {arg}")),
            _ => args.cart = arg.into(),
        }
    }
    if args.cart.as_os_str().is_empty() { Err("usage: fablecart-isolated CART.wasm [--window] [--saves DIR]".into()) } else { Ok(args) }
}

/// Times of each frame and of each picture, in milliseconds.
#[derive(Default)]
struct Measures {
    computing: Vec<f64>,
    /// The way to the other process and back, without its own work.
    travel: Vec<f64>,
    drawing: Vec<f64>,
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

/// The window, and what the player does with it.
struct Screen {
    sdl: Sdl,
    pads: Vec<Pad>,
    /// Buttons that went down since the last frame: a key can go down and up between two of them.
    tapped: u64,
    leave: bool,
    restart: bool,
}

impl Screen {
    fn look(&mut self) {
        while let Some(event) = self.sdl.event() {
            self.take(&event);
        }
    }

    fn take(&mut self, event: &Event) {
        match event.kind {
            sdl::QUIT => self.leave = true,
            sdl::KEY_DOWN if event.key() == (ESCAPE, false) => self.leave = true,
            sdl::KEY_DOWN if event.key() == (F11, false) => self.sdl.toggle_fullscreen(),
            sdl::PAD_ADDED | sdl::PAD_REMOVED => self.pads = self.sdl.pads(std::mem::take(&mut self.pads), inputs::described),
            sdl::KEY_DOWN => {
                self.restart |= event.key() == (ENTER, false);
                self.tapped |= inputs::key(event.key().0);
            }
            _ => {}
        }
    }

    /// Shows the last picture again while the game process works for long.
    fn meanwhile(&mut self) -> bool {
        self.look();
        self.sdl.show(NORMAL);
        self.sdl.present();
        !self.leave
    }
}

/// How a game ended.
enum End {
    /// The player leaves, or the recording is over.
    Left,
    Stopped(String),
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let cart = fs::read(&args.cart).map_err(|e| format!("{}: {e}", args.cart.display()))?;
    let script = args.inputs.as_ref().map(|path| InputScript::parse(&fs::read_to_string(path)?).map_err(Box::<dyn Error>::from)).transpose()?;
    let sdl = Sdl::open("Fablecart", WIDTH, HEIGHT, !args.window)?;
    let mut screen = Screen { pads: sdl.pads(Vec::new(), inputs::described), sdl, tapped: 0, leave: false, restart: false };
    screen.sdl.picture(&vec![0; PICTURE_BYTES]);
    loop {
        let why = match play(args, &cart, script.as_ref(), &mut screen)? {
            End::Left => return Ok(()),
            End::Stopped(why) => why,
        };
        eprintln!("the game stopped: {why}");
        if !explain(args, &mut screen, &why) {
            return if args.frames.is_some() { Err("the window went on without the game".into()) } else { Ok(()) };
        }
    }
}

/// The game stopped, the window did not. Says whether to play again.
fn explain(args: &Args, screen: &mut Screen, why: &str) -> bool {
    let message = format!("The game stopped.\n\n{why}\n\nEnter: play again\nEscape: leave");
    (screen.leave, screen.restart) = (false, false);
    let mut pictures = 0;
    while !screen.leave && !screen.restart {
        screen.look();
        let held = inputs::held(&screen.sdl, &screen.pads, 1);
        screen.restart |= held & 1 << 6 != 0 && pictures > AFTER_A_STOP / 2;
        screen.sdl.show(DARK);
        screen.sdl.write(&message);
        screen.sdl.present();
        std::thread::sleep(Duration::from_millis(10));
        pictures += 1;
        if args.frames.is_some() && pictures >= AFTER_A_STOP {
            return false;
        }
    }
    screen.restart
}

fn play(args: &Args, cart: &[u8], script: Option<&InputScript>, screen: &mut Screen) -> Result<End, Box<dyn Error>> {
    macro_rules! ask {
        ($link:expr, $request:expr) => {
            match $link.ask(&$request, || screen.meanwhile()) {
                Ok(answer) => answer,
                Err(_) if screen.leave => return Ok(End::Left),
                Err(why) => return Ok(End::Stopped(why)),
            }
        };
    }
    let opening = Instant::now();
    let mut link = Link::start(&args.trial, args.log)?;
    let Answer::Ready { title, id, players } = ask!(link, Request::Cart { counted: !args.uncounted, bytes: cart.to_vec() }) else {
        return Ok(End::Stopped("the game process sent a wrong answer".into()));
    };
    screen.sdl.set_title(if title.is_empty() { "Fablecart" } else { &title });
    let place = args.saves.as_ref().map(|folder| save_place(folder, &id, &args.cart));
    let save = place.as_ref().and_then(|path| fs::read(path).ok()).or_else(|| script?.save.clone());
    ask!(link, Request::Start { save });
    let ready = milliseconds(opening.elapsed());

    let (mut pace, mut speaker, mut measures) = (Pace::default(), Speaker::new(), Measures::default());
    let (mut rgba, mut sound) = (vec![0; PICTURE_BYTES], vec![0; BLOCK * 2]);
    let (mut frame, mut leaving) = (0, 0);
    // Turns since the last picture.
    let mut since = args.every;
    let started = Instant::now();
    let mut last = started;
    'game: loop {
        screen.look();
        if screen.leave {
            break;
        }
        let now = Instant::now();
        let wanted = pace.frames((now - last).as_secs_f64());
        last = now;
        let mut showing = Duration::ZERO;
        for turn in 1..=wanted {
            since += 1;
            let (buttons, mouse) = match script {
                Some(script) => (script.buttons(frame), script.mouse(frame)),
                None => (inputs::held(&screen.sdl, &screen.pads, players as usize) | screen.tapped, Default::default()),
            };
            // Only pictures that are shown are built. The others still wait for the screen: it gives the rhythm.
            let draw = turn == wanted && since >= args.every;
            let begin = Instant::now();
            let Answer::Turn(done) = ask!(link, Request::Turn { buttons, mouse, draw }) else {
                return Ok(End::Stopped("the game process sent a wrong answer".into()));
            };
            let asked = begin.elapsed();
            frame = done.frame;
            if done.computed {
                screen.tapped = 0;
                leaving = if script.is_none() && buttons & START_AND_SELECT == START_AND_SELECT { leaving + 1 } else { 0 };
            }
            if args.report.is_some() {
                measure(&mut measures, &done, asked);
            }
            if screen.sdl.has_sound() {
                link.shared.read_sound(&mut sound);
                let waiting = screen.sdl.waiting();
                let mut samples = speaker.block(&sound, waiting);
                if args.mute {
                    samples.fill(0);
                }
                screen.sdl.play(&samples);
                if args.report.is_some() {
                    measures.queued.push(waiting);
                }
            }
            if done.drawn {
                let begin = Instant::now();
                since = 0;
                link.shared.read_picture(&mut rgba);
                screen.sdl.picture(&rgba);
                showing += begin.elapsed() + Duration::from_nanos(done.drawing_ns);
            }
            if let (Some(place), Some(save)) = (&place, &done.save) {
                keep(place, save).unwrap_or_else(|e| eprintln!("{}: {e}", place.display()));
            }
            if args.frames.is_some_and(|limit| frame >= limit) {
                break 'game;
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
        screen.sdl.show(NORMAL);
        let drawn = Instant::now();
        screen.sdl.present();
        if args.report.is_some() {
            measures.showing.push(milliseconds(showing + (drawn - begin)));
            measures.waiting.push(milliseconds(drawn.elapsed()));
            measures.shown.push(milliseconds(started.elapsed()));
            measures.up_to.push(measures.computing.len());
        }
    }
    if let Some(path) = &args.picture {
        fs::write(path, &rgba)?;
    }
    if let Some(path) = &args.report {
        let about = screen.sdl.describe();
        let report = serde_json::json!({
            "computer": { "video": about.video, "renderer": about.renderer, "vsync": about.vsync, "screen": about.size, "rate": about.rate, "sound": about.audio },
            "follows_screen": pace.follows_screen, "seconds": started.elapsed().as_secs_f64(), "ready_ms": ready,
            "sound": { "gaps": speaker.gaps, "dropped": speaker.dropped, "waiting_ms": speaker.average() / 48.0 },
            "queued": measures.queued, "times": measures.computing, "travel": measures.travel, "draws": measures.drawing,
            "shows": measures.showing, "waits": measures.waiting, "shown": measures.shown, "up_to": measures.up_to,
        });
        fs::write(path, report.to_string())?;
    }
    Ok(End::Left)
}

fn measure(measures: &mut Measures, turn: &Turn, asked: Duration) {
    let [computing, drawing] = [turn.computing_ns, turn.drawing_ns].map(Duration::from_nanos);
    if turn.computed {
        measures.computing.push(milliseconds(computing));
    }
    if turn.drawn {
        measures.drawing.push(milliseconds(drawing));
    }
    measures.travel.push(milliseconds(asked.saturating_sub(computing).saturating_sub(drawing)));
}

/// The id of a game belongs to it, whatever the name of its file. It comes from the game: only plain characters.
fn save_place(folder: &Path, id: &str, cart: &Path) -> PathBuf {
    let safe = !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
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

/// The same attempts without and with the sandbox. Without it they must all work, or they would prove nothing.
fn probe_both() -> Result<(), Box<dyn Error>> {
    let folder = std::env::temp_dir().join(format!("fablecart-probe-{}", std::process::id()));
    fs::create_dir(&folder)?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port().to_string();
    let mut wrong = 0;
    for (trial, expected) in [("probe-free", "DONE"), ("probe", "refused")] {
        fs::write(folder.join("secret"), "x")?;
        fs::write(folder.join("extra"), "x")?;
        let output = link::command(trial)?.arg(&folder).arg(&port).output()?;
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        print!("{text}");
        let results: Vec<&str> = text.lines().skip(1).collect();
        wrong += results.iter().filter(|line| !line.starts_with(expected)).count() + usize::from(results.is_empty());
    }
    fs::remove_dir_all(&folder)?;
    if wrong == 0 { Ok(()) } else { Err(format!("{wrong} attempts did not go as expected").into()) }
}

fn main() {
    let list: Vec<String> = std::env::args().skip(1).collect();
    if let [first, trial, rest @ ..] = &list[..] && first == game::PROCESS {
        game::main(trial, rest);
    }
    let result = if list == ["--probe"] { probe_both() } else { parse_args(&list).map_err(Into::into).and_then(|args| run(&args)) };
    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
