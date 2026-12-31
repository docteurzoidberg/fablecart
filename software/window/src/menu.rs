//! The console without a game: shows its start and its menu, which the core draws, and tells which game to open.

use crate::{Args, game::wire::PICTURE_BYTES, library::{self, Found, Known, Played}, pace::Pace, play, screen::Screen, speaker::Speaker, version};
use console_core::{BLOCK, shell::{Act, Shell}};
use std::{error::Error, fs, path::Path, time::{Duration, Instant}};

const NORMAL: u8 = 255;
/// Buttons of the first player that go back.
const BACK: u64 = 1 << 5;
const DAY: u64 = 24 * 60 * 60;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Shows the shell, and plays its sounds.
struct Stage {
    shell: Shell,
    speaker: Speaker,
    rgba: Vec<u8>,
    frame: u32,
}

impl Stage {
    fn new(place: &str) -> Self {
        Self { shell: Shell::new(version(), place), speaker: Speaker::new(), rgba: vec![0; PICTURE_BYTES], frame: 0 }
    }

    /// Goes on until something must be done, or until `over` says so. Nothing when the window closes. `before` runs before each picture.
    fn show(&mut self, args: &Args, screen: &mut Screen, mut before: impl FnMut(&mut Shell), over: impl Fn(&Shell, u32) -> bool) -> Option<Act> {
        let mut pace = Pace::default();
        let mut last = Instant::now();
        screen.forget();
        self.speaker.rest();
        while !over(&self.shell, self.frame) {
            screen.look();
            if screen.asked.leave {
                return None;
            }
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
                let act = self.shell.turn(buttons, mouse);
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
    Stage::new("").show(args, screen, |_| {}, |shell, _| shell.has_started());
}

/// `Dec 28`, or a word for the last two days.
fn day(screen: &Screen, time: u64, now: u64) -> String {
    let date = |time| screen.sdl.date(time);
    let (year, month, number) = date(time);
    if date(time) == date(now) {
        "today".into()
    } else if date(time) == date(now.saturating_sub(DAY)) {
        "yesterday".into()
    } else {
        let month = MONTHS.get(month as usize - 1).copied().unwrap_or_default();
        if year == date(now).0 { format!("{month} {number}") } else { format!("{month} {number} {year}") }
    }
}

/// From the start of the console until the player leaves it.
pub fn run(args: &Args, screen: &mut Screen) -> Result<(), Box<dyn Error>> {
    let root = library::root(&std::env::current_dir()?.canonicalize()?);
    let mut stage = Stage::new(&root.file_name().unwrap_or_default().to_string_lossy());
    let mut known = Known::default();
    loop {
        screen.sdl.set_title("Fablecart");
        let mut played = Played::read(args.played.as_deref());
        let mut found = library::find(&root);
        library::sort(&mut found, &played);
        let now = library::now();
        let line = |one: &Found, known: &Known, played: &Played| library::game(one, known.get(&one.file), played.time(one).map(|time| day(screen, time, now)).unwrap_or_default(), version());
        // A card that is new only changes its own line, and when it was played stays the same.
        let lines: Vec<_> = found.iter().map(|one| line(one, &known, &played)).collect();
        let days: Vec<String> = lines.iter().map(|game| game.played.clone()).collect();
        stage.shell.set_games(lines);
        let unread = found.iter().filter(|one| known.get(&one.file).is_none()).map(|one| one.file.clone()).collect();
        let cards = library::describe(unread);
        let read = |shell: &mut Shell| {
            for (file, about) in cards.try_iter() {
                if let Some(index) = found.iter().position(|one| one.file == file) {
                    shell.set_game(index, library::game(&found[index], Some(&about), days[index].clone(), version()));
                }
                known.keep(file, about);
            }
        };
        let act = stage.show(args, screen, read, |_, frame| args.frames.is_some_and(|limit| frame >= limit));
        if let Some(path) = &args.picture {
            fs::write(path, &stage.rgba)?;
        }
        // The cards that were not read yet wait for the end of the game.
        drop(cards);
        let Some(Act::Play(index)) = act else { return Ok(()) };
        let file = &found[index].file;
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
