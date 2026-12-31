//! Plays a cartridge in a window, without a browser. The game runs in another program, fablecart-game, which has no right at all.
//!
//! fablecart-window [CART.wasm] [--fullscreen] [--mute] [--saves DIR] [--states DIR] [--record DIR] [--translated DIR] [--played FILE]
//!                  [--site ADDRESS --online DIR] [--options FILE]
//!                  [--inputs FILE] [--frames N] [--picture FILE] [--report FILE] [--pictures N]
//! fablecart-window --prepare DIR ENGINE.wasm [LIBRARY.wasm]...
//!
//! Without a cartridge, the menu shows the games of the repository of the player, or of this folder.
//!
//! F11 changes between the window and the whole screen. Escape, START and SELECT held for a second, or another window in front stop the
//! game for a moment; Escape then leaves.
//! --saves keeps what each game saves in this folder, --record writes there what the player does, as N.inputs.
//! --translated keeps there the programs translated for this processor: the next opening is much shorter.
//! --played remembers there when each game was played.
//! --site is where the menu finds the games of others, --online where they stay on this computer.
//! --options keeps there what the player chooses for the console. Without it, a choice lasts as long as the window.
//! --prepare does it before the first game, without a window, for the engine of the games in TypeScript: alone, then with each library.
//! For the tests and the measures, without the start of the console: --inputs plays a recording at normal speed, --frames leaves after N frames, --picture keeps the last picture as raw RGBA,
//! --report writes the times of every frame. --pictures shows N pictures a second at most: the game keeps its speed. --mute plays silence: the
//! sound card still gives its rhythm.
//!
//! Ends with the code 3 when no window can be opened: whoever started it can then do something else.

mod inputs;
mod library;
mod measures;
mod menu;
mod mouse;
mod online;
mod pace;
mod play;
mod record;
mod saves;
mod screen;
mod sdl;
mod speaker;
mod states;
mod words;

use console_core::{InputScript, LIBRARY_PREFIX, TURNS_PER_SECOND, pack, shell::Options};
use std::{error::Error, fs, path::{Path, PathBuf}, process::ExitCode};
use window::{game::{self, link::Link}, translated::{self, Translated}};

const NO_WINDOW: u8 = 3;

pub struct Args {
    /// Nothing for the menu.
    pub cart: Option<PathBuf>,
    pub fullscreen: bool,
    pub mute: bool,
    pub saves: Option<PathBuf>,
    /// Where the states of the games go. Without it, the menu during a game does not have them.
    pub states: Option<PathBuf>,
    pub record: Option<PathBuf>,
    pub translated: Option<PathBuf>,
    pub played: Option<PathBuf>,
    /// The site of the games, and where they stay on this computer. Without both, the menu says that the site does not answer.
    pub site: Option<String>,
    pub online: Option<PathBuf>,
    pub options: Option<PathBuf>,
    pub script: Option<InputScript>,
    pub frames: Option<u32>,
    pub picture: Option<PathBuf>,
    pub report: Option<PathBuf>,
    /// Turns of the console between two pictures.
    pub every: u32,
    /// How the game process goes wrong, for the tests.
    pub trial: String,
    /// Numbers of keys, one every 800 ms. 0 is none.
    #[cfg(feature = "trials")]
    pub typed: Vec<i32>,
}

impl Args {
    fn parse(list: &[String]) -> Result<Self, Box<dyn Error>> {
        let mut args = Self {
            cart: None, fullscreen: false, mute: false, saves: None, states: None, record: None, translated: None, played: None, site: None, online: None, options: None, script: None, frames: None, picture: None, report: None, every: 1, trial: "none".into(),
            #[cfg(feature = "trials")]
            typed: Vec::new(),
        };
        let mut list = list.iter();
        while let Some(arg) = list.next() {
            let mut value = || list.next().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--fullscreen" => args.fullscreen = true,
                "--mute" => args.mute = true,
                "--saves" => args.saves = Some(value()?.into()),
                "--states" => args.states = Some(value()?.into()),
                "--record" => args.record = Some(value()?.into()),
                "--translated" => args.translated = Some(value()?.into()),
                "--played" => args.played = Some(value()?.into()),
                "--site" => args.site = Some(value()?.clone()),
                "--online" => args.online = Some(value()?.into()),
                "--options" => args.options = Some(value()?.into()),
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
                #[cfg(feature = "trials")]
                "--type" => args.typed = value()?.split(',').map(str::parse).collect::<Result<_, _>>()?,
                _ if arg.starts_with("--") => return Err(format!("unknown option {arg}").into()),
                _ => args.cart = Some(arg.into()),
            }
        }
        Ok(args)
    }

    /// Nobody is there to press a button.
    pub fn alone(&self) -> bool {
        self.script.is_some() || self.frames.is_some()
    }
}

/// The version of the console. Only the manifest of the command decides it.
fn version() -> &'static str {
    include_str!("../../command/Cargo.toml").lines().find_map(|line| line.strip_prefix("version = ")).map_or("", |version| version.trim_matches('"'))
}

/// A library takes a part of the memory of the engine, which is then another program.
fn prepare(folder: &Path, engine: &str, libraries: &[String]) -> Result<(), Box<dyn Error>> {
    let read = |file: &str| fs::read(file).map_err(|e| format!("{file}: {e}"));
    let engine = read(engine)?;
    let mut carts = vec![engine.clone()];
    for library in libraries {
        let mut cart = engine.clone();
        pack(&mut cart, &format!("{LIBRARY_PREFIX}library"), &read(library)?);
        carts.push(cart);
    }
    for cart in carts {
        Link::start("none")?.load(&cart, Some(&Translated::new(folder)), || true)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let list: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(feature = "trials")]
    if let [first, folder, port] = &list[..] && first == "--probe" {
        window::game::trials::probe(folder, port);
        return ExitCode::SUCCESS;
    }
    let failed = |error: &dyn std::fmt::Display, code: u8| {
        eprintln!("error: {error}");
        ExitCode::from(code)
    };
    if let [first, folder, engine, libraries @ ..] = &list[..] && first == "--prepare" {
        return match prepare(folder.as_ref(), engine, libraries) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => failed(&error, 1),
        };
    }
    // Everything that can be wrong with the files comes before a window appears.
    let ready = Args::parse(&list).and_then(|args| {
        let cart = args.cart.clone().map(|file| fs::read(&file).map(|cart| (file.clone(), cart)).map_err(|e| format!("{}: {e}", file.display()))).transpose()?;
        Ok((args, cart))
    });
    let (args, cart) = match ready {
        Ok(ready) => ready,
        Err(error) => return failed(&error, 1),
    };
    let mut options = args.options.as_ref().and_then(|place| fs::read_to_string(place).ok()).map(|text| Options::parse(&text)).unwrap_or_default();
    options.full_screen |= args.fullscreen;
    let mut screen = match screen::Screen::open(options, args.options.clone()) {
        Ok(screen) => screen,
        Err(error) => return failed(&error, NO_WINDOW),
    };
    #[cfg(feature = "trials")]
    screen.types(&args.typed);
    let result = match &cart {
        None => menu::run(&args, &mut screen),
        Some((file, cart)) => {
            if !args.alone() {
                menu::start(&args, &mut screen);
            }
            menu::note(&args, file);
            if screen.asked.leave { Ok(()) } else { play::run(&args, file, cart, &mut screen) }
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failed(&error, 1),
    }
}
