//! Plays one game: a turn of the console for each sixtieth of a second, whatever the screen.

use crate::{Args, game::{link::Link, wire::{Answer, PICTURE_BYTES, Request}}, measures::Measures, pace::Pace, record::Recorder, saves, screen::Screen, speaker::Speaker, translated::Translated};
use console_core::{BLOCK, TURNS_PER_SECOND};
use std::{error::Error, fs, path::{Path, PathBuf}, time::{Duration, Instant}};

const START_AND_SELECT: u64 = 0b1100_0000;
/// Frames that START and SELECT must be held to stop the game.
const HELD: u32 = TURNS_PER_SECOND;
/// Pictures shown after a game that stopped, when nobody is there.
const AFTER_A_STOP: u32 = 60;
const NORMAL: u8 = 255;
const DARK: u8 = 70;

/// How a game ended.
enum End {
    /// The player leaves, or the recording is over.
    Left,
    Stopped(String),
}

/// Plays the game of this file, until the player leaves it.
pub fn run(args: &Args, file: &Path, cart: &[u8], screen: &mut Screen) -> Result<(), Box<dyn Error>> {
    loop {
        let why = match play(args, file, cart, screen)? {
            End::Left => return Ok(()),
            End::Stopped(why) => why,
        };
        screen.hold_mouse(false);
        println!("stopped: {why}");
        if !explain(args, screen, &why) {
            return if args.alone() { Err(format!("the game stopped: {why}").into()) } else { Ok(()) };
        }
    }
}

/// Shows a message over the last picture until the player presses something. Says whether to go on. `most` is the number of pictures to show at most.
fn message(screen: &mut Screen, text: &str, most: Option<u32>) -> bool {
    screen.forget();
    // A button held since before the message says nothing.
    let mut before = screen.held(1);
    let mut pictures = 0;
    loop {
        screen.look();
        let held = screen.held(1);
        if screen.asked.leave || screen.asked.escape {
            return false;
        }
        if screen.asked.anything || held & !before != 0 {
            screen.forget();
            return true;
        }
        before = held;
        screen.sdl.show(DARK);
        screen.sdl.write(text);
        screen.sdl.present();
        // Some screens do not make the program wait.
        std::thread::sleep(Duration::from_millis(10));
        pictures += 1;
        if most.is_some_and(|most| pictures >= most) {
            return false;
        }
    }
}

/// The game stopped, the window did not. Says whether to play again.
fn explain(args: &Args, screen: &mut Screen, why: &str) -> bool {
    message(screen, &format!("THE GAME STOPPED\n\n{why}\n\nAny button: play again\nEscape: leave"), args.alone().then_some(AFTER_A_STOP))
}

/// Shows the last picture again while the game process works for long.
fn meanwhile(screen: &mut Screen) -> bool {
    screen.look();
    screen.sdl.show(NORMAL);
    screen.sdl.present();
    !screen.asked.leave
}

struct Player<'a> {
    args: &'a Args,
    link: Link,
    players: u32,
    /// Where the save of the player goes.
    place: Option<PathBuf>,
    recorder: Option<Recorder>,
    speaker: Speaker,
    measures: Measures,
    rgba: Vec<u8>,
    sound: Vec<i16>,
    /// The frame to compute next.
    frame: u32,
    /// The next turn does not compute it: the last one was too heavy.
    waiting: bool,
    wants_mouse: bool,
    /// Frames since START and SELECT are held.
    asking: u32,
    /// Turns since the last picture.
    since: u32,
}

impl<'a> Player<'a> {
    /// Asks the game process. `None` when the player left meanwhile.
    fn ask(link: &mut Link, request: &Request, screen: &mut Screen) -> Result<Option<Answer>, String> {
        match link.ask(request, || meanwhile(screen)) {
            Ok(answer) => Ok(Some(answer)),
            Err(_) if screen.asked.leave => Ok(None),
            Err(why) => Err(why),
        }
    }

    fn open(args: &'a Args, file: &Path, cart: &[u8], screen: &mut Screen) -> Result<Option<Self>, String> {
        let wrong = || "the game process sent a wrong answer".to_owned();
        let opening = Instant::now();
        let mut link = Link::start(&args.trial).map_err(|e| e.to_string())?;
        let kept = args.translated.as_deref().map(Translated::new);
        match link.load(cart, kept.as_ref(), || meanwhile(screen)) {
            Err(_) if screen.asked.leave => return Ok(None),
            loaded => loaded?,
        }
        let Some(answer) = Self::ask(&mut link, &Request::Open, screen)? else { return Ok(None) };
        let Answer::Ready { title, id, players } = answer else { return Err(wrong()) };
        screen.sdl.set_title(if title.is_empty() { "Fablecart" } else { &title });
        let place = args.saves.as_ref().map(|folder| saves::place(folder, &id, file));
        let save = place.as_ref().and_then(|path| fs::read(path).ok()).or_else(|| args.script.as_ref()?.save.clone());
        let mut recorder = args.record.as_ref().map(|folder| Recorder::new(folder));
        if let (Some(recorder), Some(save)) = (&mut recorder, &save) {
            recorder.found(save);
        }
        let Some(answer) = Self::ask(&mut link, &Request::Start { save }, screen)? else { return Ok(None) };
        let Answer::Started = answer else { return Err(wrong()) };
        Ok(Some(Self {
            args, link, players, place, recorder,
            speaker: Speaker::new(), measures: Measures::new(opening.elapsed()), rgba: vec![0; PICTURE_BYTES], sound: vec![0; BLOCK * 2],
            frame: 0, waiting: false, wants_mouse: false, asking: 0, since: args.every,
        }))
    }

    /// One turn of the console. Gives the time spent for the picture, or nothing when the player left.
    fn turn(&mut self, screen: &mut Screen, may_draw: bool) -> Result<Option<Duration>, String> {
        self.since += 1;
        let (mut buttons, mut mouse) = (0, Default::default());
        // During the other turns, what the player does waits for the next frame.
        if !self.waiting {
            (buttons, mouse) = match &self.args.script {
                Some(script) => (script.buttons(self.frame), script.mouse(self.frame)),
                None => (screen.take_buttons(self.players), screen.mouse.take(self.wants_mouse)),
            };
            let held = (0..4).any(|player| buttons >> (16 * player) & START_AND_SELECT == START_AND_SELECT);
            self.asking = if held { self.asking + 1 } else { 0 };
            if let Some(recorder) = &mut self.recorder {
                recorder.hold(self.frame, buttons, mouse, self.wants_mouse);
            }
        }
        // Only pictures that are shown are built. The others still wait for the screen: it gives the rhythm.
        let draw = may_draw && self.since >= self.args.every;
        let begin = Instant::now();
        let Some(answer) = Self::ask(&mut self.link, &Request::Turn { buttons, mouse, draw }, screen)? else { return Ok(None) };
        let Answer::Turn(done) = answer else { return Err("the game process sent a wrong answer".into()) };
        self.measures.turn(&done, begin.elapsed());
        (self.frame, self.waiting, self.wants_mouse) = (done.frame, done.waiting, done.wants_mouse);
        if self.args.script.is_none() {
            screen.hold_mouse(self.wants_mouse);
        }
        if screen.sdl.has_sound() {
            self.link.shared.read_sound(&mut self.sound);
            let mut samples = self.speaker.block(&self.sound, screen.sdl.waiting());
            if self.args.mute {
                samples.fill(0);
            }
            screen.sdl.play(&samples);
        }
        if let (Some(place), Some(save)) = (&self.place, &done.save) {
            saves::keep(place, save).unwrap_or_else(|e| eprintln!("{}: {e}", place.display()));
        }
        let begin = Instant::now();
        if done.drawn {
            self.since = 0;
            self.link.shared.read_picture(&mut self.rgba);
            screen.sdl.picture(&self.rgba);
        }
        Ok(Some(begin.elapsed() + Duration::from_nanos(done.drawing_ns)))
    }

    /// The player stops the game for a moment, and the game does not know it. Says whether to go on.
    fn pause(&mut self, screen: &mut Screen) -> bool {
        // What was played is safe, whatever happens next.
        let _ = self.recorder.as_ref().and_then(Recorder::write);
        screen.hold_mouse(false);
        self.asking = 0;
        let go_on = message(screen, "PAUSED\n\nAny button: go on\nEscape: leave", None);
        self.speaker.rest();
        screen.hold_mouse(go_on && self.wants_mouse);
        go_on
    }

    fn play(&mut self, screen: &mut Screen) -> Result<(), String> {
        let mut pace = Pace::default();
        let over = |frame: u32| self.args.frames.is_some_and(|limit| frame >= limit);
        screen.forget();
        screen.asked.away = !screen.sdl.has_focus();
        let mut last = Instant::now();
        while !over(self.frame) {
            screen.look();
            if screen.asked.leave {
                break;
            }
            // The first picture is there before any pause.
            if !self.args.alone() && self.frame > 0 && (screen.asked.escape || screen.asked.away || self.asking >= HELD) {
                if !self.pause(screen) {
                    break;
                }
                last = Instant::now();
            }
            let now = Instant::now();
            let wanted = pace.frames((now - last).as_secs_f64());
            last = now;
            let mut showing = Duration::ZERO;
            for turn in 1..=wanted {
                let Some(time) = self.turn(screen, turn == wanted || over(self.frame + 1))? else { return Ok(()) };
                showing += time;
                if over(self.frame) {
                    break;
                }
            }
            if wanted == 0 {
                std::thread::sleep(Duration::from_secs_f64(pace.wait().clamp(0.0, 0.002)));
                continue;
            }
            let begin = Instant::now();
            screen.sdl.show(NORMAL);
            let drawn = Instant::now();
            screen.sdl.present();
            self.measures.picture(showing + (drawn - begin), drawn.elapsed());
        }
        if let Some(path) = &self.args.report {
            fs::write(path, self.measures.report(&screen.sdl, &pace, &self.speaker)).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(())
    }
}

fn play(args: &Args, file: &Path, cart: &[u8], screen: &mut Screen) -> Result<End, Box<dyn Error>> {
    let mut player = match Player::open(args, file, cart, screen) {
        Ok(Some(player)) => player,
        Ok(None) => return Ok(End::Left),
        Err(why) => return Ok(End::Stopped(why)),
    };
    let result = player.play(screen);
    if let Some(recorder) = &mut player.recorder {
        if let Err(why) = &result {
            recorder.stopped(why);
        }
        if let Some(file) = recorder.write() {
            println!("recorded: {file}");
        }
    }
    if let Err(why) = result {
        return Ok(End::Stopped(why));
    }
    if let Some(path) = &args.picture {
        fs::write(path, &player.rgba)?;
    }
    Ok(End::Left)
}
