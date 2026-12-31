//! The games of the site: the list, what comes from the network, and the download. The host asks the site, and nothing here waits for it.

use super::{Act, COLUMN, COVER_WIDTH, Cover, Game, Question, SIDE, Screen, Shell, style::{self, BLUE, FOOTER, GREEN, MIST, NIGHT, SLATE, WHITE, YELLOW}};

/// Whether this computer has a game of the site.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kept {
    #[default]
    No,
    /// The site has another version.
    Old,
    Same,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    pub game: Game,
    pub description: String,
    pub kept: Kept,
}

/// What the player waits for. The host takes it with `wanted`, and may take its time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Want {
    /// Answered by `offer` or `silent`.
    List,
    /// The last version of this game, answered by `arrived` or `lost`.
    Get(usize),
    /// The player went away: what is under way has no use any more.
    Nothing,
}

#[derive(Default)]
enum Site {
    #[default]
    Asked,
    /// Why there is no list.
    Silent(String),
    Listed,
}

#[derive(Default)]
pub(super) struct Online {
    site: Site,
    pub(super) offers: Vec<Offer>,
    pub(super) chosen: usize,
    pub(super) top: usize,
    want: Option<Want>,
    percent: u32,
    pub(super) ready: bool,
}

impl Shell {
    pub fn wanted(&mut self) -> Option<Want> {
        self.online.want.take()
    }

    pub fn offers(&self) -> &[Offer] {
        &self.online.offers
    }

    /// The game that the player looks at.
    pub fn looks_at(&self) -> Option<usize> {
        Some(self.online.chosen).filter(|index| self.screen == Screen::Online && *index < self.online.offers.len())
    }

    /// The list of the site.
    pub fn offer(&mut self, offers: Vec<Offer>) {
        self.online = Online { site: Site::Listed, offers, ..Default::default() };
        self.colored = None;
    }

    /// The site gave no list. `why` is a sentence for the player.
    pub fn silent(&mut self, why: &str) {
        self.online = Online { site: Site::Silent(why.to_uppercase()), ..Default::default() };
        if self.screen == Screen::Online {
            self.sound("error");
        }
    }

    pub fn set_offer_cover(&mut self, index: usize, cover: Cover) {
        if let Some(offer) = self.online.offers.get_mut(index) {
            offer.game.cover = Some(cover);
            self.colored = None;
        }
    }

    /// How much of the game is there.
    pub fn progress(&mut self, percent: u32) {
        self.online.percent = percent.min(100);
    }

    /// The game is on this computer: the next turn opens it.
    pub fn arrived(&mut self) {
        if self.screen == Screen::Getting {
            self.online.ready = true;
            if let Some(offer) = self.online.offers.get_mut(self.online.chosen) {
                offer.kept = Kept::Same;
            }
        }
    }

    /// The game did not come. `why` is a short sentence.
    pub fn lost(&mut self, why: &str) {
        if self.screen == Screen::Getting {
            self.screen = Screen::Online;
            self.refuse(why);
        }
    }

    pub(super) fn ask_site(&mut self) {
        self.online = Online { want: Some(Want::List), ..Default::default() };
    }

    pub(super) fn forget_wait(&mut self) {
        self.online.want = Some(Want::Nothing);
    }

    fn get(&mut self) {
        (self.online.want, self.online.percent) = (Some(Want::Get(self.online.chosen)), 0);
        self.screen = Screen::Getting;
    }

    pub(super) fn accept_online(&mut self) -> Option<Act> {
        match &self.online.site {
            Site::Asked => return None,
            Site::Silent(_) => self.ask_site(),
            Site::Listed => {
                let offer = self.online.offers.get(self.online.chosen)?;
                self.answer = 0;
                match (offer.kept, &offer.game.later) {
                    (Kept::Same, _) => {
                        self.sound("accept");
                        return Some(Act::Online(self.online.chosen));
                    }
                    (Kept::Old, _) => self.screen = Screen::Ask(Question::Update),
                    (Kept::No, Some(_)) => self.screen = Screen::Ask(Question::LaterOnline),
                    (Kept::No, None) => self.get(),
                }
            }
        }
        self.sound("accept");
        None
    }

    /// The player answered to a question about a game of the site.
    pub(super) fn answer_online(&mut self) -> Option<Act> {
        self.sound("accept");
        if self.answer == 0 {
            // The version that is here still plays.
            self.screen = Screen::Online;
            return Some(Act::Online(self.online.chosen));
        }
        self.get();
        None
    }

    /// Both questions about a game of the site: what they say depends on the console that made it.
    pub(super) fn offer_question(&self, question: Question) -> (String, String, i32, [&'static str; 2]) {
        let later = self.online.offers.get(self.online.chosen).and_then(|offer| offer.game.later.as_ref());
        let made = later.map(|version| format!("IT WAS MADE WITH FABLECART {version}, AND YOUR CONSOLE IS {}. IT MAY STOP, OR NOT START.", self.version)).unwrap_or_default();
        if question == Question::Update {
            let text = format!("YOUR PROGRESS STAYS. THE STATES THAT YOU SAVED ONLY WORK WITH THE OLD VERSION. {made}");
            return ("A NEW VERSION".into(), text, BLUE, ["PLAY OLD", "UPDATE"]);
        }
        ("MADE FOR A LATER CONSOLE".into(), made, BLUE, ["BACK", "TRY"])
    }

    pub(super) fn draw_online(&mut self) {
        match &self.online.site {
            Site::Asked => self.message("ONLINE", "ASKING THE SITE", "THE LIST OF THE GAMES IS COMING.", &[("B", "BACK")]),
            Site::Silent(why) => {
                let text = format!("{why} THE GAMES THAT YOU HAVE ARE STILL IN OPEN.");
                self.message("ONLINE", "THE SITE DOES NOT ANSWER", &text, &[("A", "TRY AGAIN"), ("B", "BACK")]);
            }
            Site::Listed if self.online.offers.is_empty() => self.message("ONLINE", "NO GAME YET", "NOBODY HAS PUBLISHED A GAME ON THE SITE.", &[("B", "BACK")]),
            Site::Listed => self.draw_offers(),
        }
    }

    fn draw_offers(&mut self) {
        let (chosen, all) = (self.online.chosen, self.online.offers.len());
        style::header(&mut self.console, "ONLINE", &format!("{} OF {all}", chosen + 1));
        self.lines(|shell, index| shell.online.offers[index].game.title.clone());
        self.draw_place(self.online.top, all);
        let Offer { game, description, kept } = self.online.offers[chosen].clone();
        self.cover(&game, chosen, 29);
        let mut about = Vec::new();
        if style::fit(&game.title, COLUMN - 16).0 != game.title.to_uppercase() {
            about.push((game.title.to_uppercase(), WHITE));
        }
        if !game.author.is_empty() {
            about.push((format!("BY {}", game.author.to_uppercase()), MIST));
        }
        if game.players > 1 {
            about.push((format!("1 TO {} PLAYERS", game.players), MIST));
        }
        match kept {
            Kept::No => {}
            Kept::Old => about.push(("A NEW VERSION IS THERE".into(), BLUE)),
            Kept::Same => about.push(("ON THIS COMPUTER".into(), GREEN)),
        }
        if let Some(version) = &game.later {
            about.push((format!("MADE WITH FABLECART {version}"), BLUE));
        }
        let mut y = 157;
        for (text, color) in about {
            style::write(&mut self.console, &style::cut(&text, COVER_WIDTH as i32), SIDE, y, color, 1);
            y += 9;
        }
        style::paragraph(&mut self.console, &description.to_uppercase(), (SIDE, y + 3, COVER_WIDTH as i32, FOOTER - y - 5), WHITE);
        style::footer(&mut self.console, &[("A", if kept == Kept::No { "DOWNLOAD AND PLAY" } else { "PLAY" }), ("B", "BACK")]);
    }

    pub(super) fn draw_getting(&mut self) {
        let title = self.online.offers.get(self.online.chosen).map(|offer| offer.game.title.clone()).unwrap_or_default();
        let (title, zoom) = style::fit(&title, 232);
        style::header(&mut self.console, "ONLINE", "");
        style::panel(&mut self.console, (36, 76, 248, 76), NIGHT, SLATE);
        style::write(&mut self.console, &title, 44, 88, WHITE, zoom);
        style::write(&mut self.console, "DOWNLOADING. IT STAYS ON THIS COMPUTER.", 44, 108, MIST, 1);
        self.console.rect(44, 128, 232, 8, SLATE);
        self.console.rect(44, 128, 232 * self.online.percent as i32 / 100, 8, YELLOW);
        style::footer(&mut self.console, &[("B", "STOP")]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{A, B, DOWN, RIGHT, tests::{press, shell}};

    fn offers(kept: &[Kept]) -> Vec<Offer> {
        kept.iter().enumerate().map(|(i, kept)| Offer { game: Game { title: format!("Game {i}"), players: 1, ..Default::default() }, description: "Do it.".into(), kept: *kept }).collect()
    }

    /// On the screen of the site, which was asked for its list.
    fn online() -> Shell {
        let mut shell = shell(1);
        press(&mut shell, DOWN);
        assert_eq!(shell.wanted(), None);
        press(&mut shell, A);
        assert_eq!(shell.wanted(), Some(Want::List));
        assert_eq!(shell.wanted(), None);
        shell
    }

    #[test]
    fn a_game_of_the_site_comes_then_opens() {
        let mut shell = online();
        shell.offer(offers(&[Kept::No; 12]));
        press(&mut shell, DOWN);
        assert_eq!(shell.looks_at(), Some(1));
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(shell.wanted(), Some(Want::Get(1)));
        shell.progress(250);
        press(&mut shell, A);
        assert_eq!((shell.wanted(), shell.looks_at()), (None, None));
        shell.arrived();
        assert_eq!(shell.turn(0, Default::default()), Some(Act::Online(1)));
        assert_eq!(shell.offers()[1].kept, Kept::Same);
        // It is here: nothing is asked any more.
        assert_eq!(press(&mut shell, A), Some(Act::Online(1)));
        assert_eq!(shell.wanted(), None);
    }

    #[test]
    fn a_silent_site_is_told_and_asked_again() {
        let mut shell = online();
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(shell.wanted(), None);
        shell.silent("Look at your connection.");
        press(&mut shell, A);
        assert_eq!(shell.wanted(), Some(Want::List));
        press(&mut shell, B);
        assert_eq!((shell.wanted(), shell.screen), (Some(Want::Nothing), Screen::Main));
        // An answer that comes too late changes no screen.
        shell.silent("Late.");
        shell.arrived();
        shell.lost("late");
        assert_eq!(shell.screen, Screen::Main);
    }

    #[test]
    fn a_download_can_stop_or_fail() {
        let mut shell = online();
        shell.offer(offers(&[Kept::No]));
        press(&mut shell, A);
        press(&mut shell, B);
        assert_eq!((shell.wanted(), shell.screen), (Some(Want::Nothing), Screen::Online));
        shell.arrived();
        assert_eq!(shell.turn(0, Default::default()), None);
        press(&mut shell, A);
        shell.lost("the site does not answer");
        assert_eq!(shell.screen, Screen::Online);
        assert_eq!(shell.offers()[0].kept, Kept::No);
    }

    #[test]
    fn an_update_is_the_choice_of_the_player() {
        let mut shell = online();
        shell.offer(offers(&[Kept::Old]));
        press(&mut shell, A);
        assert_eq!(press(&mut shell, A), Some(Act::Online(0)));
        press(&mut shell, A);
        press(&mut shell, B);
        assert_eq!((shell.wanted(), shell.screen), (None, Screen::Online));
        press(&mut shell, A);
        press(&mut shell, RIGHT);
        assert_eq!(press(&mut shell, A), None);
        assert_eq!(shell.wanted(), Some(Want::Get(0)));
    }

    #[test]
    fn a_game_for_a_later_console_asks_first() {
        let mut shell = online();
        let mut later = offers(&[Kept::No]);
        later[0].game.later = Some("0.9.0".into());
        shell.offer(later);
        press(&mut shell, A);
        // The safe answer goes back: there is no game to play here.
        assert_eq!(press(&mut shell, A), None);
        assert_eq!((shell.wanted(), shell.screen), (None, Screen::Online));
        press(&mut shell, A);
        press(&mut shell, RIGHT);
        press(&mut shell, A);
        assert_eq!(shell.wanted(), Some(Want::Get(0)));
    }

    #[test]
    fn a_hostile_list_breaks_nothing() {
        let mut shell = online();
        let long = "é".repeat(5000);
        let cover = Cover { colors: vec![0; 3], pixels: vec![9; 7] };
        shell.offer(vec![Offer { game: Game { title: long.clone(), author: long.clone(), later: Some(long.clone()), players: u32::MAX, ..Default::default() }, description: long, kept: Kept::Old }]);
        shell.set_offer_cover(0, cover.clone());
        shell.set_offer_cover(9, cover);
        for button in [DOWN, A, RIGHT, B, A, RIGHT, A, B] {
            press(&mut shell, button);
        }
        shell.console.draw_picture();
    }
}
