//! The menu during a game, over its last picture, and the states of this game.

use super::{Act, COLUMN, COVER_HEIGHT, COVER_WIDTH, Cover, LINE, Question, Screen, Shell, colors::Rgb, style::{self, Area, COVER, INK, MIST, NIGHT, RED, SLATE, WHITE}};
use crate::{HEIGHT, WIDTH};

/// The first one is written when the player leaves the game, the others when they ask for it.
pub const SLOTS: usize = 5;
/// Colors of the picture of a state: the game behind takes the others.
pub const SLOT_COLORS: usize = 152;
const BEHIND: usize = COVER as usize + SLOT_COLORS;
const BEHIND_COLORS: usize = 256 - BEHIND;
/// How much light is left to the game behind the menu, out of 256.
const LIGHT: u32 = 72;
/// Frames of the movement of the panel.
const SLIDE: i32 = 8;
const ITEMS: [&str; 6] = ["CONTINUE", "SAVE", "LOAD", "RESTART", "OPTIONS", ""];

/// A place for a state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    /// `SLOT_COLORS` at most. Nothing when the place is free.
    pub picture: Option<Cover>,
    /// In words.
    pub date: String,
    /// Seconds, to find the newest one.
    pub time: u64,
    /// Another build of the game made it: it cannot be loaded.
    pub old: bool,
}

pub(super) struct Paused {
    title: String,
    /// What the last line of the menu says: the player goes back to the menu of the console, or closes it.
    leave: &'static str,
    behind: Vec<u8>,
    slots: Vec<Slot>,
}

fn name(slot: usize) -> String {
    if slot == 0 { "AUTO".into() } else { format!("STATE {slot}") }
}

impl Shell {
    /// The menu of a game that is stopped. `rgba` is its last picture. Without `slots`, nothing can be saved.
    pub fn pause(title: &str, rgba: &[u8], slots: Vec<Slot>, has_menu: bool) -> Self {
        let mut shell = Self::new("", "");
        let dark: Vec<Rgb> = rgba.as_chunks::<4>().0.iter().map(|[r, g, b, _]| [*r, *g, *b].map(|v| (u32::from(v) * LIGHT / 256) as u8)).collect();
        let Cover { colors, pixels } = Cover::reduce(&dark, BEHIND_COLORS);
        for (index, rgb) in (BEHIND as i32..).zip(colors) {
            shell.console.set_color(index, rgb as i32);
        }
        let behind = pixels.iter().map(|pixel| pixel + BEHIND as u8).collect();
        shell.paused = Some(Paused { title: title.into(), leave: if has_menu { "MAIN MENU" } else { "QUIT" }, behind, slots });
        shell.screen = Screen::Paused;
        shell.sound("accept");
        shell
    }

    /// The state is written: the player sees it, and stays in the menu.
    pub fn saved(&mut self, index: usize, slot: Slot) {
        if let Some(old) = self.slot_mut(index) {
            *old = slot;
        }
        self.colored = None;
        self.sound("done");
        self.say(&format!("SAVED IN {}", name(index)));
    }

    /// What the player asked cannot be done.
    pub fn refuse(&mut self, why: &str) {
        self.sound("error");
        self.say(&why.to_uppercase());
    }

    fn slot_mut(&mut self, index: usize) -> Option<&mut Slot> {
        self.paused.as_mut()?.slots.get_mut(index)
    }

    fn slots(&self) -> &[Slot] {
        self.paused.as_ref().map_or(&[], |paused| &paused.slots)
    }

    fn items(&self) -> Vec<&'static str> {
        let leave = self.paused.as_ref().map_or("", |paused| paused.leave);
        let saves = !self.slots().is_empty();
        ITEMS.into_iter().filter(|item| saves || !["SAVE", "LOAD"].contains(item)).map(|item| if item.is_empty() { leave } else { item }).collect()
    }

    pub(super) fn pause_places(&self) -> Vec<(usize, Area)> {
        // Fast, then slow.
        let left = (SLIDE - self.since as i32).max(0);
        let x = 6 - COLUMN * left * left * left / (SLIDE * SLIDE * SLIDE);
        (0..self.items().len()).map(|i| (i, (x, 32 + i as i32 * 22, 100, LINE))).collect()
    }

    pub(super) fn slot_places(&self) -> Vec<(usize, Area)> {
        (0..self.slots().len()).map(|i| (i, (6, 38 + i as i32 * 22, 100, LINE))).collect()
    }

    pub(super) fn accept_paused(&mut self) -> Option<Act> {
        let item = self.items()[self.item];
        let screen = match item {
            "CONTINUE" => {
                self.sound("back");
                return Some(Act::Continue);
            }
            "SAVE" => {
                self.slot = (1..self.slots().len()).find(|i| self.slots()[*i].picture.is_none()).unwrap_or(1);
                Screen::Save
            }
            "LOAD" => {
                let newest = (0..self.slots().len()).filter(|i| self.slots()[*i].picture.is_some() && !self.slots()[*i].old).max_by_key(|i| self.slots()[*i].time);
                self.slot = newest.unwrap_or(0);
                Screen::Load
            }
            "OPTIONS" => {
                self.open_options();
                Screen::Options
            }
            "RESTART" => {
                self.answer = 0;
                Screen::Ask(Question::Restart)
            }
            _ => {
                self.sound("accept");
                return Some(Act::Leave);
            }
        };
        self.sound("accept");
        self.screen = screen;
        None
    }

    pub(super) fn accept_save(&mut self) -> Option<Act> {
        if self.slot == 0 {
            self.refuse("AUTO IS WRITTEN WHEN YOU LEAVE");
            return None;
        }
        if self.slots()[self.slot].picture.is_some() {
            self.answer = 0;
            self.sound("accept");
            self.screen = Screen::Ask(Question::Replace);
            return None;
        }
        self.screen = Screen::Paused;
        Some(Act::Save(self.slot))
    }

    pub(super) fn accept_load(&mut self) -> Option<Act> {
        let slot = &self.slots()[self.slot];
        let why = if slot.picture.is_none() {
            "NOTHING IS SAVED HERE"
        } else if slot.old {
            "MADE BY ANOTHER VERSION OF THE GAME"
        } else {
            self.sound("done");
            return Some(Act::Load(self.slot));
        };
        self.refuse(why);
        None
    }

    fn draw_behind(&mut self) {
        let Some(paused) = &self.paused else { return };
        self.console.draw_pixels(0, 0, WIDTH as i32, HEIGHT as i32, &paused.behind);
    }

    pub(super) fn draw_paused(&mut self) {
        self.draw_behind();
        let title = self.paused.as_ref().map(|paused| style::cut(&paused.title.to_uppercase(), 92)).unwrap_or_default();
        let x = self.pause_places()[0].1.0;
        style::panel(&mut self.console, (x - 10, 8, 120, 212), NIGHT, SLATE);
        style::write(&mut self.console, &title, x + 8, 18, MIST, 1);
        let items = self.items();
        self.lines(|_, index| items[index].into());
        style::footer(&mut self.console, &[("A", "ACCEPT"), ("B", "CONTINUE")]);
    }

    pub(super) fn draw_slots(&mut self, title: &str) {
        self.draw_behind();
        style::panel(&mut self.console, (-4, 8, 120, 212), NIGHT, SLATE);
        style::write(&mut self.console, title, 14, 16, WHITE, 2);
        self.lines(|_, index| name(index));
        style::panel(&mut self.console, (126, 34, 180, 160), NIGHT, SLATE);
        let (width, height) = (COVER_WIDTH as i32, COVER_HEIGHT as i32);
        let area = (136, 44, width, height);
        let slot = self.slots()[self.slot].clone();
        match slot.picture.filter(|picture| picture.is_whole() && picture.colors.len() <= SLOT_COLORS) {
            Some(picture) => self.picture(&picture, area, self.slot),
            None => {
                self.console.rect(area.0, area.1, width, height, INK);
                style::write_middle(&mut self.console, "FREE", area.0 + width / 2, area.1 + height / 2 - 2, MIST, 1);
            }
        }
        if slot.old {
            self.console.rect(area.0, area.1 + height - 9, width, 9, RED);
            style::write_middle(&mut self.console, "OTHER VERSION OF THE GAME", area.0 + width / 2, area.1 + height - 7, INK, 1);
        }
        let told = if slot.date.is_empty() { "NOTHING HERE YET".into() } else { slot.date.to_uppercase() };
        style::write(&mut self.console, &told, 136, 172, WHITE, 2);
        if self.slot == 0 {
            style::write(&mut self.console, "WRITTEN WHEN YOU LEAVE", 136, 186, MIST, 1);
        }
        style::footer(&mut self.console, &[("A", title), ("B", "BACK")]);
    }

    pub(super) fn question(&self, question: Question) -> (String, String, i32, [&'static str; 2]) {
        match question {
            Question::Later => {
                let version = self.games.get(self.game).and_then(|game| game.later.clone()).unwrap_or_default();
                let text = format!("THIS GAME WAS MADE WITH FABLECART {version}, AND YOUR CONSOLE IS {}. IT MAY STOP, OR NOT START.", self.version);
                ("MADE FOR A LATER CONSOLE".into(), text, style::BLUE, ["BACK", "TRY"])
            }
            Question::LaterOnline | Question::Update => self.offer_question(question),
            Question::Replace => {
                let date = self.slots().get(self.slot).map(|slot| slot.date.to_uppercase()).unwrap_or_default();
                (format!("REPLACE {}?", name(self.slot)), format!("IT WAS SAVED: {date}."), RED, ["KEEP IT", "REPLACE"])
            }
            Question::Restart => ("RESTART THE GAME?".into(), "WHAT YOU PLAYED SINCE THE LAST SAVE IS LOST.".into(), RED, ["GO BACK", "RESTART"]),
        }
    }

    pub(super) fn draw_question(&mut self, question: Question) {
        if self.paused.is_some() {
            self.draw_behind();
        } else {
            let online = matches!(question, Question::LaterOnline | Question::Update);
            style::header(&mut self.console, if online { "ONLINE" } else { "OPEN" }, "");
        }
        let (title, text, color, answers) = self.question(question);
        style::panel(&mut self.console, (20, 70, 280, 96), NIGHT, SLATE);
        self.console.rect(30, 81, 6, 10, color);
        style::write(&mut self.console, &title, 42, 81, WHITE, 2);
        style::paragraph(&mut self.console, &text, (42, 100, 246, 36), MIST);
        self.lines(|_, index| answers[index].into());
        style::footer(&mut self.console, &[("A", "ACCEPT"), ("B", "BACK")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MouseInput;
    use super::super::{A, B, DOWN, RIGHT, UP};

    fn press(shell: &mut Shell, button: i32) -> Option<Act> {
        let act = shell.turn(1 << button, MouseInput::default());
        assert_eq!(shell.turn(0, MouseInput::default()), None);
        assert_eq!(shell.console.take_log(), "");
        act
    }

    fn full(time: u64, old: bool) -> Slot {
        Slot { picture: Some(Cover::half(|x, _| [x as u8, 0, 9], SLOT_COLORS)), date: "today 10:00".into(), time, old }
    }

    fn pause(slots: Vec<Slot>) -> Shell {
        let rgba: Vec<u8> = (0..WIDTH * HEIGHT * 4).map(|i| (i % 251) as u8).collect();
        Shell::pause("A game", &rgba, slots, true)
    }

    #[test]
    fn a_state_is_saved_then_loaded() {
        let mut shell = pause(vec![Slot::default(); SLOTS]);
        press(&mut shell, DOWN);
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(press(&mut shell, A), Some(Act::Save(1)));
        shell.saved(1, full(5, false));
        press(&mut shell, DOWN);
        press(&mut shell, A);
        assert_eq!(press(&mut shell, A), Some(Act::Load(1)));
        assert_eq!(press(&mut shell, B), None);
        assert_eq!(press(&mut shell, B), Some(Act::Continue));
    }

    #[test]
    fn nothing_is_lost_without_a_question() {
        let mut shell = pause((0..SLOTS as u64).map(|time| full(time, time == 4)).collect());
        press(&mut shell, DOWN);
        press(&mut shell, A);
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(press(&mut shell, A), None, "the safe answer comes first");
        assert_eq!(shell.screen, Screen::Save);
        press(&mut shell, A);
        press(&mut shell, RIGHT);
        assert_eq!(press(&mut shell, A), Some(Act::Save(1)));
        // The one written when leaving is not for the player, and one of another build does not load.
        press(&mut shell, A);
        press(&mut shell, UP);
        assert_eq!(press(&mut shell, A), None);
        press(&mut shell, B);
        press(&mut shell, DOWN);
        press(&mut shell, A);
        assert_eq!(shell.slot, 3);
        press(&mut shell, DOWN);
        assert_eq!(press(&mut shell, A), None);
        press(&mut shell, B);
        press(&mut shell, DOWN);
        press(&mut shell, A);
        press(&mut shell, RIGHT);
        assert_eq!(press(&mut shell, A), Some(Act::Restart));
    }

    #[test]
    fn without_a_folder_the_menu_has_no_states() {
        let mut shell = pause(Vec::new());
        assert_eq!(shell.items(), ["CONTINUE", "RESTART", "OPTIONS", "MAIN MENU"]);
        press(&mut shell, UP);
        assert_eq!(press(&mut shell, A), Some(Act::Leave));
    }
}
