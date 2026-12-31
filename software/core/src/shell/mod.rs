//! The console without a game: its start, its menu and the list of the games. It is drawn with the functions that the games have, on a console of
//! its own, so that every host shows the same. The host finds the games, opens them, and gives the buttons.
//!
//! Its look follows `.claude/skills/console-style`.

mod check;
mod style;

use crate::{Console, HEIGHT, MouseInput, WIDTH, mouse::{CLICK, RIGHT_CLICK}};
use style::{Area, BLUE, COVER, FOOTER, GREEN, INK, LINE, MIST, NIGHT, RED, SLATE, WHITE};

pub use style::COVER_COLORS;

pub const COVER_WIDTH: usize = 160;
pub const COVER_HEIGHT: usize = 120;

const LEFT: i32 = 0;
const RIGHT: i32 = 1;
const UP: i32 = 2;
const DOWN: i32 = 3;
const A: i32 = 4;
const B: i32 = 5;
const START: i32 = 6;

/// Games shown at the same time.
const ROWS: usize = 9;
/// Where the right side of a screen begins.
const SIDE: i32 = 152;
const COLUMN: i32 = 132;
/// A held button acts again after this many frames, then faster.
const FIRST_REPEAT: u32 = 22;
const NEXT_REPEAT: u32 = 6;

/// The picture of a game, with its own colors.
#[derive(Clone, Debug, PartialEq)]
pub struct Cover {
    /// `COVER_COLORS` at most.
    pub colors: Vec<u32>,
    /// `COVER_WIDTH` by `COVER_HEIGHT` numbers of colors.
    pub pixels: Vec<u8>,
}

impl Cover {
    /// It comes from a cartridge, which may be hostile.
    pub fn is_whole(&self) -> bool {
        self.colors.len() <= COVER_COLORS && self.pixels.len() == COVER_WIDTH * COVER_HEIGHT && self.pixels.iter().all(|p| usize::from(*p) < self.colors.len())
    }
}

/// What the list says of a game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    pub title: String,
    pub author: String,
    /// 0 as long as its card was not read.
    pub players: u32,
    /// When it was played last, in words. Empty for never.
    pub played: String,
    /// The player makes it: its sources are here.
    pub yours: bool,
    pub cover: Option<Cover>,
    /// The version of the console that made it, when it is a later one than this one.
    pub later: Option<String>,
    /// Why it cannot be played.
    pub problem: Option<String>,
}

/// What the host must do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Opens the game of this place in the list.
    Play(usize),
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Screen {
    /// The animation, and the frames since its beginning.
    Check(u32),
    Main,
    Games,
    Online,
    /// Whether to open a game made for a later console.
    Later,
}

const MAIN: [&str; 3] = ["OPEN", "ONLINE", "QUIT"];
const ANSWERS: [&str; 2] = ["BACK", "TRY"];

pub struct Shell {
    pub console: Console,
    screen: Screen,
    version: String,
    /// The name of the folder where the games come from.
    place: String,
    games: Vec<Game>,
    /// What is selected on each screen, kept when the player comes back.
    main: usize,
    game: usize,
    answer: usize,
    /// First game shown.
    top: usize,
    /// Frames since each button of the cross is held.
    held: [u32; 4],
    /// The game whose cover gave its colors.
    colored: Option<usize>,
}

impl Shell {
    /// `place` tells the player where the games come from. Begins with the animation.
    pub fn new(version: &str, place: &str) -> Self {
        let mut console = Console::new();
        let loaded = console.load_sounds(include_bytes!("sounds.txt"));
        debug_assert_eq!(loaded, 0, "{}", console.last_error);
        style::load(&mut console);
        Self {
            console, version: version.into(), place: place.into(), screen: Screen::Check(0), games: Vec::new(), main: 0, game: 0, answer: 0, top: 0, held: [0; 4], colored: None,
        }
    }

    /// The animation is over, or the player did not want to see it.
    pub fn has_started(&self) -> bool {
        !matches!(self.screen, Screen::Check(_))
    }

    pub fn games(&self) -> &[Game] {
        &self.games
    }

    /// Replaces the list, the last game played first.
    pub fn set_games(&mut self, games: Vec<Game>) {
        self.games = games;
        (self.game, self.top) = (0, 0);
        self.colored = None;
        if self.screen == Screen::Later {
            self.screen = Screen::Games;
        }
    }

    /// Completes a game of the list.
    pub fn set_game(&mut self, index: usize, game: Game) {
        if let Some(old) = self.games.get_mut(index) {
            *old = game;
            self.colored = None;
        }
    }

    /// One frame: what the player does, then the picture and the sound, which the host takes from `console`.
    pub fn turn(&mut self, buttons: u64, mouse: MouseInput) -> Option<Act> {
        self.console.insert_mouse(mouse);
        self.console.begin_frame(buttons);
        let act = match self.screen {
            Screen::Check(t) => {
                let skipped = (0..=RIGHT_CLICK as i32).any(|button| self.pressed(button));
                self.screen = if skipped || t + 1 >= check::LENGTH { Screen::Main } else { Screen::Check(t + 1) };
                check::draw(&mut self.console, t, &self.version);
                None
            }
            _ => {
                let act = self.read();
                self.draw();
                act
            }
        };
        self.console.show_cursor(i32::from(self.has_started()));
        self.console.finish_frame();
        act
    }

    fn pressed(&mut self, button: i32) -> bool {
        self.console.button_pressed(button) == 1
    }

    fn sound(&mut self, name: &str) {
        self.console.play_sound(name.as_bytes(), -1.0, 100, 0);
    }

    /// A button of the cross, again and again while it is held.
    fn repeated(&mut self, button: i32) -> i32 {
        if self.console.button(button) == 0 {
            self.held[button as usize] = 0;
            return 0;
        }
        let pressed = self.pressed(button);
        let since = &mut self.held[button as usize];
        *since = if pressed { 0 } else { *since + 1 };
        i32::from(pressed || *since > FIRST_REPEAT && since.is_multiple_of(NEXT_REPEAT))
    }

    /// Where each thing that can be selected is, with its number.
    fn places(&self) -> Vec<(usize, Area)> {
        match self.screen {
            Screen::Main => (0..MAIN.len()).map(|i| (i, (8, 76 + i as i32 * 22, COLUMN, LINE))).collect(),
            Screen::Games => (self.top..self.games.len()).take(ROWS).map(|i| (i, (8, 28 + (i - self.top) as i32 * 20, COLUMN, LINE))).collect(),
            Screen::Later => (0..ANSWERS.len()).map(|i| (i, (120 + i as i32 * 86, 140, 86, LINE))).collect(),
            Screen::Check(_) | Screen::Online => Vec::new(),
        }
    }

    fn count(&self) -> usize {
        match self.screen {
            Screen::Games => self.games.len(),
            _ => self.places().len(),
        }
    }

    fn focus(&mut self) -> &mut usize {
        match self.screen {
            Screen::Games => &mut self.game,
            Screen::Later => &mut self.answer,
            _ => &mut self.main,
        }
    }

    fn select(&mut self, index: usize) {
        if *self.focus() == index {
            return;
        }
        *self.focus() = index;
        self.top = self.top.clamp((self.game + 1).saturating_sub(ROWS), self.game);
        self.sound("move");
    }

    fn read(&mut self) -> Option<Act> {
        if self.pressed(B) || self.pressed(RIGHT_CLICK as i32) {
            self.back();
            return None;
        }
        let steps = [LEFT, RIGHT, UP, DOWN].map(|button| self.repeated(button));
        let by = if self.screen == Screen::Later { steps[1] - steps[0] } else { steps[3] - steps[2] };
        let count = self.count();
        if count == 0 {
            return None;
        }
        if by != 0 {
            let next = (*self.focus() as i32 + by).rem_euclid(count as i32);
            self.select(next as usize);
        }
        let (x, y) = (self.console.mouse(0), self.console.mouse(1));
        let moved = (self.console.mouse(2), self.console.mouse(3)) != (0, 0);
        let click = self.pressed(CLICK as i32);
        let under = self.places().into_iter().find(|(_, (left, top, w, h))| (*left..left + w).contains(&x) && (*top..top + h).contains(&y));
        if let Some((index, _)) = under && (moved || click) {
            self.select(index);
        }
        let accepted = self.pressed(A) || self.pressed(START) || click && under.is_some();
        if accepted { self.accept() } else { None }
    }

    fn back(&mut self) {
        let before = match self.screen {
            Screen::Main | Screen::Check(_) => return,
            Screen::Games | Screen::Online => Screen::Main,
            Screen::Later => Screen::Games,
        };
        self.screen = before;
        self.sound("back");
    }

    fn accept(&mut self) -> Option<Act> {
        let (next, act) = match self.screen {
            Screen::Main => match MAIN[self.main] {
                "OPEN" => (Screen::Games, None),
                "ONLINE" => (Screen::Online, None),
                _ => (Screen::Main, Some(Act::Quit)),
            },
            Screen::Games => {
                let game = &self.games[self.game];
                if game.problem.is_some() {
                    self.sound("error");
                    return None;
                }
                self.answer = 0;
                if game.later.is_some() { (Screen::Later, None) } else { (Screen::Games, Some(Act::Play(self.game))) }
            }
            Screen::Later if self.answer == 0 => {
                self.back();
                return None;
            }
            Screen::Later => (Screen::Games, Some(Act::Play(self.game))),
            Screen::Online | Screen::Check(_) => return None,
        };
        self.screen = next;
        self.sound("accept");
        act
    }

    fn draw(&mut self) {
        style::empty(&mut self.console);
        match self.screen {
            Screen::Check(_) => {}
            Screen::Main => self.draw_main(),
            Screen::Games if self.games.is_empty() => self.draw_nothing(),
            Screen::Games => self.draw_games(),
            Screen::Online => self.message("ONLINE", "NOT OPEN YET", "THE GAMES OF THE SITE WILL BE LISTED HERE."),
            Screen::Later => self.draw_later(),
        }
    }

    fn lines(&mut self, text: impl Fn(&Self, usize) -> String) {
        let chosen = *self.focus();
        for (index, area) in self.places() {
            let text = text(self, index);
            style::line(&mut self.console, &text, area, index == chosen);
        }
    }

    fn draw_main(&mut self) {
        style::write(&mut self.console, "FABLECART", 16, 41, WHITE, 2);
        style::lights(&mut self.console, 16, 56);
        self.lines(|_, index| MAIN[index].into());
        if let Some(game) = self.games.first() {
            let (title, played) = (game.title.clone(), played(game));
            let head = if game.played.is_empty() { "A GAME TO TRY" } else { "LAST GAME" };
            style::write(&mut self.console, head, SIDE, 32, MIST, 1);
            self.cover(0, 41);
            let (title, zoom) = style::fit(&title, COVER_WIDTH as i32);
            style::write(&mut self.console, &title, SIDE, 168, WHITE, zoom);
            style::write(&mut self.console, &played, SIDE, 183, MIST, 1);
        }
        style::footer(&mut self.console, &[("A", "ACCEPT")]);
    }

    fn draw_nothing(&mut self) {
        let place = style::cut(&self.place.to_uppercase(), 160);
        self.message("OPEN", "NO GAME HERE", &format!("PUT A .WASM FILE IN THE FOLDER {place}, OR ASK YOUR AGENT TO MAKE A GAME."));
    }

    fn message(&mut self, header: &str, title: &str, text: &str) {
        style::header(&mut self.console, header, "");
        style::panel(&mut self.console, (36, 76, 248, 76), NIGHT, SLATE);
        style::write(&mut self.console, title, 44, 88, WHITE, 2);
        style::paragraph(&mut self.console, text, (44, 108, 232, 36), MIST);
        style::footer(&mut self.console, &[("B", "BACK")]);
    }

    fn draw_games(&mut self) {
        style::header(&mut self.console, "OPEN", &format!("{} OF {}", self.game + 1, self.games.len()));
        self.lines(|shell, index| shell.games[index].title.clone());
        if self.games.len() > ROWS {
            // How far down the list these games are.
            let (all, high) = (self.games.len() as i32, ROWS as i32 * 20 - 2);
            let size = (high * ROWS as i32 / all).max(8);
            let y = 28 + (high - size) * self.top as i32 / (all - ROWS as i32);
            self.console.rect(144, 28, 2, high, NIGHT);
            self.console.rect(144, y, 2, size, MIST);
        }
        self.cover(self.game, 29);
        let game = &self.games[self.game];
        let mut about = Vec::new();
        // A long title is cut in the list, never here.
        if style::fit(&game.title, COLUMN - 16).0 != game.title.to_uppercase() {
            about.push((game.title.to_uppercase(), WHITE));
        }
        if !game.author.is_empty() {
            about.push((format!("BY {}", game.author.to_uppercase()), MIST));
        }
        match game.players {
            0 => {}
            1 => about.push(("1 PLAYER".into(), MIST)),
            most => about.push((format!("1 TO {most} PLAYERS"), MIST)),
        }
        about.push((played(game), MIST));
        if game.yours {
            about.push(("YOU MAKE THIS GAME".into(), GREEN));
        }
        if let Some(version) = &game.later {
            about.push((format!("MADE WITH FABLECART {version}"), BLUE));
        }
        let problem = game.problem.clone();
        for (y, (text, color)) in (157..FOOTER).step_by(9).zip(about) {
            style::write(&mut self.console, &style::cut(&text, COVER_WIDTH as i32), SIDE, y, color, 1);
        }
        if let Some(problem) = problem {
            style::panel(&mut self.console, (SIDE, 193, COVER_WIDTH as i32, 28), RED, RED);
            style::paragraph(&mut self.console, &problem.to_uppercase(), (SIDE + 6, 199, COVER_WIDTH as i32 - 12, 18), INK);
        }
        style::footer(&mut self.console, &[("A", "PLAY"), ("B", "BACK")]);
    }

    fn draw_later(&mut self) {
        let version = self.games[self.game].later.clone().unwrap_or_default();
        style::header(&mut self.console, "OPEN", "");
        let text = format!("THIS GAME WAS MADE WITH FABLECART {version}, AND YOUR CONSOLE IS {}. IT MAY STOP, OR NOT START.", self.version);
        style::panel(&mut self.console, (20, 70, 280, 96), NIGHT, SLATE);
        self.console.rect(30, 81, 6, 10, BLUE);
        style::write(&mut self.console, "MADE FOR A LATER CONSOLE", 42, 81, WHITE, 2);
        style::paragraph(&mut self.console, &text, (42, 100, 246, 36), MIST);
        self.lines(|_, index| ANSWERS[index].into());
        style::footer(&mut self.console, &[("A", "ACCEPT"), ("B", "BACK")]);
    }

    fn cover(&mut self, index: usize, y: i32) {
        let area = (SIDE, y, COVER_WIDTH as i32, COVER_HEIGHT as i32);
        let game = &self.games[index];
        if let Some(cover) = game.cover.as_ref().filter(|cover| cover.is_whole()) {
            if self.colored != Some(index) {
                for (color, rgb) in (COVER..).zip(&cover.colors) {
                    self.console.set_color(color, *rgb as i32);
                }
                self.colored = Some(index);
            }
            let pixels: Vec<u8> = cover.pixels.iter().map(|pixel| pixel + COVER as u8).collect();
            self.console.draw_pixels(area.0, area.1, area.2, area.3, &pixels);
        } else {
            style::label(&mut self.console, &game.title, area);
        }
        style::frame(&mut self.console, area, SLATE);
    }
}

fn played(game: &Game) -> String {
    if game.played.is_empty() { "NEVER PLAYED".into() } else { format!("PLAYED: {}", game.played.to_uppercase()) }
}

const _: () = assert!(SIDE as usize + COVER_WIDTH < WIDTH && (FOOTER as usize) < HEIGHT);

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(games: usize) -> Shell {
        let mut shell = Shell::new("0.2.0", "~/games");
        shell.set_games((0..games).map(|i| Game { title: format!("Game {i}"), players: 1, ..Default::default() }).collect());
        press(&mut shell, A);
        assert!(shell.has_started());
        shell
    }

    /// Down, then up again.
    fn press(shell: &mut Shell, button: i32) -> Option<Act> {
        let act = shell.turn(1 << button, MouseInput::default());
        assert_eq!(shell.turn(0, MouseInput::default()), None);
        assert_eq!(shell.console.take_log(), "");
        act
    }

    #[test]
    fn the_start_ends_by_itself_and_is_heard() {
        let (mut shell, mut heard) = (Shell::new("0.2.0", ""), 0);
        for _ in 0..check::LENGTH {
            assert!(!shell.has_started());
            assert_eq!(shell.turn(0, MouseInput::default()), None);
            heard += usize::from(shell.console.sound.output().iter().any(|v| *v != 0));
        }
        assert!(shell.has_started() && heard > 100, "{heard}");
        assert_eq!(shell.console.take_log(), "");
    }

    #[test]
    fn a_game_is_chosen_in_the_list() {
        let mut shell = shell(12);
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(press(&mut shell, A), Some(Act::Play(0)));
        press(&mut shell, UP);
        assert_eq!(press(&mut shell, START), Some(Act::Play(11)));
        assert_eq!(shell.top, 3);
        press(&mut shell, DOWN);
        assert_eq!((shell.game, shell.top), (0, 0));
        // Held: it goes on by itself.
        for _ in 0..60 {
            shell.turn(1 << DOWN, MouseInput::default());
        }
        assert!(shell.game > 4, "{}", shell.game);
        press(&mut shell, B);
        press(&mut shell, B);
        press(&mut shell, UP);
        assert_eq!(press(&mut shell, A), Some(Act::Quit));
    }

    #[test]
    fn the_mouse_points_and_clicks() {
        let mut shell = shell(3);
        let at = |x, y| MouseInput { position: Some((x, y)), ..Default::default() };
        shell.turn(0, at(20, 80));
        shell.turn(1 << CLICK, at(20, 80));
        assert_eq!(shell.screen, Screen::Games);
        // The button is still down: the next screen does not see a click.
        assert_eq!(shell.turn(1 << CLICK, at(20, 80)), None);
        shell.turn(0, at(20, 70));
        assert_eq!(shell.turn(1 << CLICK, at(20, 70)), Some(Act::Play(2)));
        shell.turn(0, at(300, 200));
        assert_eq!(shell.turn(1 << CLICK, at(300, 200)), None);
        shell.turn(1 << RIGHT_CLICK, at(300, 200));
        assert_eq!(shell.screen, Screen::Main);
    }

    #[test]
    fn a_game_that_may_not_work_asks_or_refuses() {
        let mut shell = shell(2);
        shell.set_game(0, Game { title: "New".into(), later: Some("0.9.0".into()), ..Default::default() });
        shell.set_game(1, Game { title: "Broken".into(), problem: Some("This file is not a game".into()), ..Default::default() });
        press(&mut shell, A);
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(shell.screen, Screen::Games);
        press(&mut shell, A);
        press(&mut shell, RIGHT);
        assert_eq!(press(&mut shell, A), Some(Act::Play(0)));
        press(&mut shell, DOWN);
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(shell.screen, Screen::Games);
    }

    #[test]
    fn a_hostile_card_breaks_nothing() {
        for games in [0, 1] {
            let mut shell = shell(games);
            let cover = Cover { colors: vec![0; 3], pixels: vec![9; COVER_WIDTH * COVER_HEIGHT] };
            let long = "é".repeat(5000);
            shell.set_game(0, Game { title: long.clone(), author: long.clone(), played: long.clone(), problem: Some(long), cover: Some(cover), players: u32::MAX, ..Default::default() });
            for button in [A, A, UP, DOWN, B, DOWN, A, B, LEFT, RIGHT] {
                press(&mut shell, button);
            }
            shell.console.draw_picture();
        }
    }
}
