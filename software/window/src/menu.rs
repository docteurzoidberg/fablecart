//! Shows the menus, which the core draws, and tells what the player chose. The console without a game: its start, then the list of the games.

use crate::{Args, game::wire::PICTURE_BYTES, library::{self, Found, Known, Played}, online::{Online, Site}, pace::Pace, play, screen::Screen, speaker::Speaker, version, words};
use console_core::{BLOCK, shell::{Act, Shell, Want}};
use std::{error::Error, fs, path::Path, time::{Duration, Instant}};

const NORMAL: u8 = 255;
/// Buttons of the first player that go back.
const BACK: u64 = 1 << 5;

/// Shows the shell, and plays its sounds.
pub struct Stage {
    pub shell: Shell,
    speaker: Speaker,
    rgba: Vec<u8>,
    frame: u32,
}

impl Stage {
    pub fn new(shell: Shell) -> Self {
        Self { shell, speaker: Speaker::new(), rgba: vec![0; PICTURE_BYTES], frame: 0 }
    }

    /// Goes on until something must be done, or until `over` says so. Nothing when the window closes. `before` runs before each picture.
    pub fn show(&mut self, args: &Args, screen: &mut Screen, mut before: impl FnMut(&mut Shell), over: impl Fn(&Shell, u32) -> bool) -> Option<Act> {
        let mut pace = Pace::default();
        let mut last = Instant::now();
        screen.forget();
        self.speaker.rest();
        while !over(&self.shell, self.frame) {
            screen.look();
            if screen.asked.leave {
                return None;
            }
            screen.rest();
            // F11 changes them too.
            self.shell.options.clone_from(screen.options());
            before(&mut self.shell);
            let now = Instant::now();
            let wanted = pace.frames((now - last).as_secs_f64());
            last = now;
            if wanted == 0 {
                std::thread::sleep(Duration::from_secs_f64(pace.wait().clamp(0.0, 0.002)));
                continue;
            }
            for _ in 0..wanted {
                let (buttons, mouse) = match &args.script {
                    Some(script) => (script.buttons(self.frame), script.mouse(self.frame)),
                    None => {
                        let escape = if std::mem::take(&mut screen.asked.escape) { BACK } else { 0 };
                        (screen.take_buttons(1) | escape, screen.mouse.take(false))
                    }
                };
                self.shell.console.insert_devices(args.script.as_ref().map_or_else(|| screen.devices(1), |script| script.devices(self.frame)));
                let act = self.shell.turn(buttons, mouse);
                screen.choose(&self.shell.options);
                self.frame += 1;
                self.sound(args, screen);
                if act.is_some() || over(&self.shell, self.frame) {
                    self.picture(screen);
                    return act;
                }
            }
            self.picture(screen);
        }
        None
    }

    fn sound(&mut self, args: &Args, screen: &Screen) {
        if !screen.sdl.has_sound() {
            return;
        }
        let mut samples = self.speaker.block(&self.shell.console.sound.output()[..BLOCK * 2], screen.sdl.waiting());
        if args.mute {
            samples.fill(0);
        }
        screen.sdl.play(&samples);
    }

    fn picture(&mut self, screen: &Screen) {
        self.shell.console.draw_picture();
        self.shell.console.write_rgba(&mut self.rgba);
        screen.sdl.picture(&self.rgba);
        screen.sdl.show(NORMAL);
        screen.sdl.present();
    }
}

/// The start of the console alone, before a game that was already chosen. Its last picture stays while the game opens.
pub fn start(args: &Args, screen: &mut Screen) {
    if !screen.options().animation {
        return;
    }
    Stage::new(Shell::new(version(), "")).show(args, screen, |_| {}, |shell, _| shell.has_started());
}

/// From the start of the console until the player leaves it.
pub fn run(args: &Args, screen: &mut Screen) -> Result<(), Box<dyn Error>> {
    let root = library::root(&std::env::current_dir()?.canonicalize()?);
    let mut stage = Stage::new(Shell::new(version(), &root.file_name().unwrap_or_default().to_string_lossy()));
    if !screen.options().animation {
        stage.shell.skip_start();
    }
    let mut known = Known::default();
    let site = args.site.as_deref().zip(args.online.as_deref()).map(|(address, folder)| Site::new(address, folder)).transpose()?;
    let mut online = site.map(|site| Online::new(site));
    loop {
        screen.sdl.set_title("Fablecart");
        let mut played = Played::read(args.played.as_deref());
        let mut found = library::find(&root, args.online.as_deref());
        library::sort(&mut found, &played);
        let line = |one: &Found, known: &Known, played: &Played| library::game(one, known.get(&one.file), played.time(one).map(|time| words::day(screen, time)).unwrap_or_default(), version());
        // A card that is new only changes its own line, and when it was played stays the same.
        let lines: Vec<_> = found.iter().map(|one| line(one, &known, &played)).collect();
        let days: Vec<String> = lines.iter().map(|game| game.played.clone()).collect();
        stage.shell.set_games(lines);
        let unread = found.iter().filter(|one| known.get(&one.file).is_none()).map(|one| one.file.clone()).collect();
        let cards = library::describe(unread);
        let computer = screen.sdl.languages();
        let read = |shell: &mut Shell| {
            for (file, about) in cards.try_iter() {
                if let Some(index) = found.iter().position(|one| one.file == file) {
                    shell.set_game(index, library::game(&found[index], Some(&about), days[index].clone(), version()));
                }
                known.keep(file, about);
            }
            match &mut online {
                Some(online) => {
                    let chosen = shell.options.language;
                    online.turn(shell, if chosen.is_empty() { &computer } else { chosen });
                }
                None if shell.wanted() == Some(Want::List) => shell.silent("This console was started without its address."),
                None => {}
            }
        };
        let act = stage.show(args, screen, read, |_, frame| args.frames.is_some_and(|limit| frame >= limit));
        if let Some(path) = &args.picture {
            fs::write(path, &stage.rgba)?;
        }
        // The cards that were not read yet wait for the end of the game.
        drop(cards);
        let file = match act {
            Some(Act::Play(index)) => Some(found[index].file.clone()),
            Some(Act::Online(index)) => online.as_ref().and_then(|online| online.file(index)),
            _ => None,
        };
        let Some(file) = &file else { return Ok(()) };
        if args.alone() {
            println!("chosen: {}", file.display());
            return Ok(());
        }
        played.note(file);
        play::run(args, file, &fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?, screen)?;
        if screen.asked.leave {
            return Ok(());
        }
    }
}

/// A game given on the command line is played too.
pub fn note(args: &Args, cart: &Path) {
    if let (Some(place), Ok(cart)) = (&args.played, cart.canonicalize()) {
        Played::read(Some(place)).note(&cart);
    }
}
