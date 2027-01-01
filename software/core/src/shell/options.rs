//! What the player chooses for the whole console. The host keeps it, and does it.

use super::{A, LEFT, LINE, RIGHT, START, Screen, Shell, style::{self, Area, FOOTER, INK, MIST, NIGHT, SLATE, WHITE, YELLOW}};
use crate::{Device, WIDTH, mouse::CLICK};

pub const LOUDEST: u8 = 10;
const SELECT_BUTTON: i32 = 7;
const SELECT: u64 = 1 << SELECT_BUTTON;
const START_AND_SELECT: u64 = 1 << 6 | SELECT;

/// What opens the menu during a game, held for a second. Escape always does it, at once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Opens {
    #[default]
    StartSelect,
    Select,
    Escape,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub full_screen: bool,
    /// From 0 to `LOUDEST`.
    pub volume: u8,
    /// One picture out of two: the game keeps its speed.
    pub fewer_pictures: bool,
    pub opens: Opens,
    /// Of the texts of the games. Empty for those of the computer.
    pub language: &'static str,
    /// The start of the console.
    pub animation: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { full_screen: false, volume: LOUDEST, fewer_pictures: false, opens: Opens::default(), language: "", animation: true }
    }
}

const SWITCH: [&str; 2] = ["OFF", "ON"];
const OPENS: [(Opens, &str); 3] = [(Opens::StartSelect, "start+select"), (Opens::Select, "select"), (Opens::Escape, "escape")];
/// Its code, and its own name for itself.
const LANGUAGES: [(&str, &str); 8] = [
    ("", "MY COMPUTER"), ("en", "ENGLISH"), ("fr", "FRANÇAIS"), ("de", "DEUTSCH"), ("es", "ESPAÑOL"), ("it", "ITALIANO"), ("pt", "PORTUGUÊS"), ("nl", "NEDERLANDS"),
];
/// The name of each option, and what it does when its name does not say it.
const LINES: [(&str, &str); 6] = [
    ("FULL SCREEN", "F11 DOES IT TOO, AT ANY TIME."), ("VOLUME", ""), ("FPS", "30 SAVES THE BATTERY. THE GAME KEEPS ITS SPEED."),
    ("CONTROLS", "THE KEYS, THE BUTTONS, AND WHAT OPENS THE MENU DURING A GAME."), ("GAME LANGUAGE", "FOR THE GAMES THAT HAVE IT, THE NEXT TIME THEY START."), ("BOOTSPLASH", "WHAT THE CONSOLE SHOWS WHEN IT STARTS."),
];
const VOLUME: usize = 1;
const CONTROLS: usize = 3;
/// The buttons of the console, in the order of the list of CONTROLS, with their numbers. The cross has one name.
const BUTTONS: [(&str, i32); 9] = [("D-PAD", 14), ("A", 4), ("B", 5), ("X", 8), ("Y", 9), ("L", 10), ("R", 11), ("START", 6), ("SELECT", 7)];
/// Where the columns of this list begin: the button, its key, its place on the gamepad.
const COLUMNS: [i32; 3] = [16, 116, 216];
/// The bars of the volume: the first one begins one step further.
const BARS: i32 = 214;
const STEP: i32 = 8;

impl Options {
    /// One line for each, `name=value`. What is not understood keeps its usual value: a later console may have written it.
    pub fn parse(text: &str) -> Self {
        let mut options = Self::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let value = value.trim();
            let switch = |usual: bool| match value {
                "on" => true,
                "off" => false,
                _ => usual,
            };
            match name.trim() {
                "full-screen" => options.full_screen = switch(options.full_screen),
                "volume" => options.volume = value.parse().ok().filter(|volume| *volume <= LOUDEST).unwrap_or(options.volume),
                "fps" => options.fewer_pictures = [("60", false), ("30", true)].iter().find(|(name, _)| *name == value).map_or(options.fewer_pictures, |(_, fewer)| *fewer),
                "menu" => options.opens = OPENS.iter().find(|(_, name)| *name == value).map_or(options.opens, |(opens, _)| *opens),
                "language" => options.language = LANGUAGES.iter().find(|(code, _)| *code == value).map_or(options.language, |(code, _)| code),
                "bootsplash" => options.animation = switch(options.animation),
                _ => {}
            }
        }
        options
    }

    pub fn text(&self) -> String {
        let switch = |on: bool| if on { "on" } else { "off" };
        format!("full-screen={}\nvolume={}\nfps={}\nmenu={}\nlanguage={}\nbootsplash={}\n", switch(self.full_screen), self.volume, self.fps(), OPENS[self.opens as usize].1, self.language, switch(self.animation))
    }

    /// Whether one of the players holds what opens the menu. 16 buttons for each.
    pub fn asks_menu(&self, buttons: u64) -> bool {
        let wanted = match self.opens {
            Opens::StartSelect => START_AND_SELECT,
            Opens::Select => SELECT,
            Opens::Escape => return false,
        };
        (0..4).any(|player| buttons >> (16 * player) & wanted == wanted)
    }

    fn spoken(&self) -> usize {
        LANGUAGES.iter().position(|(code, _)| *code == self.language).unwrap_or(0)
    }

    fn fps(&self) -> &'static str {
        ["60", "30"][usize::from(self.fewer_pictures)]
    }

    fn value(&self, line: usize) -> &'static str {
        match line {
            0 => SWITCH[usize::from(self.full_screen)],
            2 => self.fps(),
            4 => LANGUAGES[self.spoken()].1,
            5 => SWITCH[usize::from(self.animation)],
            _ => "",
        }
    }

    fn change(&mut self, line: usize, by: i32) {
        match line {
            0 => self.full_screen = !self.full_screen,
            2 => self.fewer_pictures = !self.fewer_pictures,
            CONTROLS => {}
            4 => self.language = LANGUAGES[(self.spoken() as i32 + by).rem_euclid(LANGUAGES.len() as i32) as usize].0,
            5 => self.animation = !self.animation,
            _ => self.volume = (i32::from(self.volume) + by).clamp(0, i32::from(LOUDEST)) as u8,
        }
    }
}

impl Shell {
    pub(super) fn option_places(&self) -> Vec<(usize, Area)> {
        (0..LINES.len()).map(|i| (i, (8, 34 + i as i32 * 24, 304, LINE))).collect()
    }

    /// The only line of CONTROLS that can be chosen: the list under it only tells.
    pub(super) fn control_places(&self) -> Vec<(usize, Area)> {
        vec![(0, (8, 30, 304, LINE))]
    }

    /// Left and right change what is selected. `under` tells whether the mouse is on it.
    pub(super) fn read_option(&mut self, steps: [i32; 4], under: bool) {
        let mut by = steps[RIGHT as usize] - steps[LEFT as usize];
        let click = under && self.pressed(CLICK as i32);
        let accepted = self.pressed(A) || self.pressed(START) || click;
        let before = self.options.clone();
        if self.screen == Screen::Controls {
            let by = if by == 0 { i32::from(accepted) } else { by };
            self.options.opens = OPENS[(self.options.opens as i32 + by).rem_euclid(OPENS.len() as i32) as usize].0;
            if by != 0 {
                self.sound("move");
            }
            return;
        }
        if accepted && self.option == CONTROLS {
            self.screen = Screen::Controls;
            self.sound("accept");
            return;
        }
        if click && self.option == VOLUME {
            let bar = (self.console.mouse(0) - BARS).div_euclid(STEP);
            // Beside the bars, a click is for the line, which is already selected.
            if bar >= 0 {
                self.options.volume = bar.min(i32::from(LOUDEST)) as u8;
            }
        } else if accepted {
            by = 1;
        }
        if by != 0 {
            self.options.change(self.option, by);
        }
        if self.options != before {
            self.sound("move");
        }
    }

    pub(super) fn draw_options(&mut self) {
        if self.paused.is_some() {
            style::panel(&mut self.console, (0, 0, WIDTH as i32, FOOTER), NIGHT, SLATE);
        }
        style::header(&mut self.console, "OPTIONS", "");
        for (index, area) in self.option_places() {
            let chosen = index == self.option;
            style::line(&mut self.console, LINES[index].0, area, chosen);
            let y = area.1;
            if index == VOLUME {
                for bar in 1..=i32::from(LOUDEST) {
                    let on = bar <= i32::from(self.options.volume);
                    // What is off keeps its place, as a line at the bottom.
                    let (top, high) = if on { (y + 4, 10) } else { (y + 12, 2) };
                    self.console.rect(BARS + bar * STEP, top, 6, high, if chosen { INK } else if on { WHITE } else { MIST });
                }
                continue;
            }
            let value = self.options.value(index);
            style::write(&mut self.console, value, 302 - style::wide(value, 2), y + 5, if chosen { INK } else { MIST }, 2);
        }
        style::write(&mut self.console, LINES[self.option].1, 16, 188, MIST, 1);
        let does = if self.option == CONTROLS { ("A", "OPEN") } else { ("LEFT RIGHT", "CHANGE") };
        style::footer(&mut self.console, &[does, ("B", "BACK")]);
    }

    pub(super) fn draw_controls(&mut self) {
        if self.paused.is_some() {
            style::panel(&mut self.console, (0, 0, WIDTH as i32, FOOTER), NIGHT, SLATE);
        }
        style::header(&mut self.console, "CONTROLS", "");
        let area = self.control_places()[0].1;
        style::line(&mut self.console, "OPEN THE MENU", area, true);
        // With the names of what the player holds.
        let [start, select] = [START, SELECT_BUTTON].map(|button| self.console.button_name(button));
        let value = match self.options.opens {
            Opens::StartSelect => format!("{start}+{select}"),
            Opens::Select => format!("{select} 1 SECOND"),
            Opens::Escape => "ESCAPE ONLY".into(),
        };
        let zoom = if style::wide(&value, 2) + style::wide("OPEN THE MENU", 2) + 28 <= area.2 { 2 } else { 1 };
        style::write(&mut self.console, &value, 302 - style::wide(&value, zoom), area.1 + if zoom == 2 { 5 } else { 7 }, INK, zoom);
        style::write(&mut self.console, "DURING A GAME, HELD FOR ONE SECOND. ESCAPE ALWAYS WORKS.", COLUMNS[0], 53, MIST, 1);
        // Without a gamepad, those of a usual one.
        let held = self.console.device(0);
        let pad = if held == Device::Keyboard { Device::Gamepad } else { held };
        for (x, title) in COLUMNS.into_iter().zip(["BUTTON", "KEYBOARD", "GAMEPAD"]) {
            style::write(&mut self.console, title, x, 70, MIST, 1);
        }
        for (y, (name, button)) in (81..).step_by(16).zip(BUTTONS) {
            for (x, (text, color)) in COLUMNS.into_iter().zip([(name, MIST), (Device::Keyboard.button(button as u32), WHITE), (pad.button(button as u32), WHITE)]) {
                style::write(&mut self.console, text, x, y, color, 2);
            }
        }
        style::footer(&mut self.console, &[("LEFT RIGHT", "CHANGE"), ("B", "BACK")]);
    }

    pub(super) fn open_options(&mut self) {
        self.option = 0;
        self.screen = Screen::Options;
    }
}

const _: () = assert!(YELLOW != WHITE && BARS + (LOUDEST as i32 + 1) * STEP <= 304);

#[cfg(test)]
mod tests {
    use super::{super::{B, DOWN, Slot, UP, tests::{press, shell}}, *};
    use crate::MouseInput;

    fn options() -> Shell {
        let mut shell = shell(1);
        for button in [DOWN, DOWN, A] {
            press(&mut shell, button);
        }
        assert_eq!(shell.screen, Screen::Options);
        shell
    }

    #[test]
    fn every_option_changes_and_stays() {
        let mut shell = options();
        for button in [RIGHT, DOWN, LEFT, LEFT, DOWN, A, DOWN, RIGHT, A, LEFT, B, DOWN, RIGHT, RIGHT, DOWN, START, B] {
            assert_eq!(press(&mut shell, button), None);
        }
        let wanted = Options { full_screen: true, volume: 8, fewer_pictures: true, opens: Opens::Escape, language: "fr", animation: false };
        assert_eq!((shell.screen, &shell.options), (Screen::Main, &wanted));
        assert_eq!(Options::parse(&wanted.text()), wanted);
    }

    #[test]
    fn the_volume_stops_at_both_ends() {
        let mut shell = options();
        press(&mut shell, DOWN);
        press(&mut shell, RIGHT);
        assert_eq!(shell.options.volume, LOUDEST);
        // Held.
        for _ in 0..200 {
            shell.turn(1 << LEFT, MouseInput::default());
        }
        assert_eq!(shell.options.volume, 0);
        let at = |x| MouseInput { position: Some((x, 34 + 24 + 5)), ..Default::default() };
        shell.turn(0, at(250));
        shell.turn(1 << CLICK, at(250));
        assert_eq!(shell.options.volume, 4);
        shell.turn(0, at(30));
        shell.turn(1 << CLICK, at(30));
        assert_eq!(shell.options.volume, 4);
    }

    #[test]
    fn a_strange_file_keeps_the_usual_values() {
        for text in ["", "volume=99\nfull-screen=maybe\nfps=50\nmenu=\nlanguage=xx\nnew-thing=7\n\0=\n=", "volume=-1"] {
            assert_eq!(Options::parse(text), Options::default(), "{text}");
        }
        assert_eq!(Options::parse(" volume = 3 \r\n").volume, 3);
    }

    #[test]
    fn the_menu_opens_with_the_chosen_buttons() {
        let asks = |opens, buttons| Options { opens, ..Default::default() }.asks_menu(buttons);
        assert!(asks(Opens::StartSelect, 0b1100_0000 << 16) && !asks(Opens::StartSelect, 0b1000_0000 | 0b0100_0000 << 16));
        assert!(asks(Opens::Select, 0b1000_0001) && !asks(Opens::Escape, u64::MAX));
    }

    #[test]
    fn the_controls_have_the_names_of_what_the_player_holds() {
        let picture = |device| {
            let mut shell = options();
            shell.console.insert_devices([device; 4]);
            for button in [DOWN, DOWN, DOWN, A] {
                press(&mut shell, button);
            }
            assert_eq!(shell.screen, Screen::Controls);
            shell.console.draw_picture();
            shell.console.frame_hash()
        };
        let pictures = [Device::Keyboard, Device::Xbox, Device::PlayStation, Device::Nintendo].map(picture);
        assert!((1..4).all(|i| !pictures[..i].contains(&pictures[i])));
    }

    #[test]
    fn they_are_also_in_the_menu_of_a_game() {
        let mut shell = Shell::pause("Game", &[0; WIDTH * crate::HEIGHT * 4], vec![Slot::default(); 5], true);
        for button in [UP, UP, A, RIGHT, B] {
            assert_eq!(press(&mut shell, button), None);
        }
        assert!(shell.options.full_screen && shell.screen == Screen::Paused);
        shell.console.draw_picture();
    }
}
