//! Plays a cartridge in a window, without a browser. The game runs in another process, which has no right at all.
//!
//! fablecart-window CART.wasm [--fullscreen] [--mute] [--saves DIR] [--record DIR]
//!                  [--inputs FILE] [--frames N] [--picture FILE] [--report FILE] [--pictures N]
//!
//! F11 changes between the window and the whole screen. Escape, START and SELECT held for a second, or another window in front stop the
//! game for a moment; Escape then leaves.
//! --saves keeps what each game saves in this folder, --record writes there what the player does, as N.inputs.
//! For the tests and the measures: --inputs plays a recording at normal speed, --frames leaves after N frames, --picture keeps the last picture as raw RGBA,
//! --report writes the times of every frame. --pictures shows N pictures a second at most: the game keeps its speed. --mute plays silence: the
//! sound card still gives its rhythm.
//!
//! Ends with the code 3 when no window can be opened: whoever started it can then do something else.

mod game;
mod inputs;
mod measures;
mod mouse;
mod pace;
mod play;
mod record;
mod saves;
mod screen;
mod sdl;
mod speaker;

use console_core::{InputScript, TURNS_PER_SECOND};
use std::{error::Error, fs, path::PathBuf, process::ExitCode};

const NO_WINDOW: u8 = 3;

pub struct Args {
    pub cart: PathBuf,
    pub fullscreen: bool,
    pub mute: bool,
    pub saves: Option<PathBuf>,
    pub record: Option<PathBuf>,
    pub script: Option<InputScript>,
    pub frames: Option<u32>,
    pub picture: Option<PathBuf>,
    pub report: Option<PathBuf>,
    /// Turns of the console between two pictures.
    pub every: u32,
    /// How the game process goes wrong, for the tests.
    pub trial: String,
}

impl Args {
    fn parse(list: &[String]) -> Result<Self, Box<dyn Error>> {
        let mut args = Self {
            cart: PathBuf::new(), fullscreen: false, mute: false, saves: None, record: None, script: None, frames: None, picture: None, report: None, every: 1, trial: "none".into(),
        };
        let mut list = list.iter();
        while let Some(arg) = list.next() {
            let mut value = || list.next().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--fullscreen" => args.fullscreen = true,
                "--mute" => args.mute = true,
                "--saves" => args.saves = Some(value()?.into()),
                "--record" => args.record = Some(value()?.into()),
                "--inputs" => {
                    let file = value()?;
                    args.script = Some(InputScript::parse(&fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?)?);
                }
                "--frames" => args.frames = Some(value()?.parse().map_err(|_| "--frames needs a number")?),
                "--picture" => args.picture = Some(value()?.into()),
                "--report" => args.report = Some(value()?.into()),
                "--pictures" => {
                    let pictures = value()?.parse().ok().filter(|n| (1..=TURNS_PER_SECOND).contains(n));
                    args.every = TURNS_PER_SECOND / pictures.ok_or(format!("--pictures needs a number from 1 to {TURNS_PER_SECOND}"))?;
                }
                #[cfg(feature = "trials")]
                "--trial" => args.trial = value()?.clone(),
                _ if arg.starts_with("--") => return Err(format!("unknown option {arg}").into()),
                _ => args.cart = arg.into(),
            }
        }
        if args.cart.as_os_str().is_empty() { Err("usage: fablecart-window CART.wasm [--fullscreen] [--saves DIR]".into()) } else { Ok(args) }
    }

    /// Nobody is there to press a button.
    pub fn alone(&self) -> bool {
        self.script.is_some() || self.frames.is_some()
    }
}

fn main() -> ExitCode {
    let list: Vec<String> = std::env::args().skip(1).collect();
    if let [first, trial, rest @ ..] = &list[..] && first == game::process::PROCESS {
        game::process::main(trial, rest);
    }
    let failed = |error: &dyn std::fmt::Display, code: u8| {
        eprintln!("error: {error}");
        ExitCode::from(code)
    };
    // Everything that can be wrong with the files comes before a window appears.
    let ready = Args::parse(&list).and_then(|args| {
        let cart = fs::read(&args.cart).map_err(|e| format!("{}: {e}", args.cart.display()))?;
        Ok((args, cart))
    });
    let (args, cart) = match ready {
        Ok(ready) => ready,
        Err(error) => return failed(&error, 1),
    };
    let mut screen = match screen::Screen::open(args.fullscreen) {
        Ok(screen) => screen,
        Err(error) => return failed(&error, NO_WINDOW),
    };
    match play::run(&args, &cart, &mut screen) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failed(&error, 1),
    }
}
