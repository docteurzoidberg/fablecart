//! What the console tells a game about its players: the language of the first one, and the names of the buttons on what each one holds.
//!
//! A replay has both, so that it shows the same pictures: `language fr` and `300 device 2:xbox` in its inputs.

use crate::{Console, PLAYER_BITS, card::{CARD, MAX_PLAYERS}, mouse::{CLICK, RIGHT_CLICK}};

/// Four directions with one name, only for `button_name`.
const CROSS: u32 = 14;

/// What a player holds. The first gamepad of a player comes before the keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(u8)]
pub enum Device {
    /// The names of the console itself: for the tests, and for a gamepad that has them.
    #[default]
    Gamepad,
    Keyboard,
    Xbox,
    PlayStation,
    PlayStation5,
    Nintendo,
}

pub type Devices = [Device; MAX_PLAYERS as usize];

/// Their names in the inputs, then those of A, B, START, SELECT, X, Y, L, R and the cross: 8 characters at most. The console has A on the right and
/// B at the bottom: on a gamepad for the Xbox, these places are B and A.
const DEVICES: [(Device, &str, [&str; 9]); 6] = [
    (Device::Gamepad, "gamepad", ["A", "B", "START", "SELECT", "X", "Y", "L", "R", "D-PAD"]),
    (Device::Keyboard, "keyboard", ["X", "C", "ENTER", "R SHIFT", "S", "D", "E", "R", "ARROWS"]),
    (Device::Xbox, "xbox", ["B", "A", "MENU", "VIEW", "Y", "X", "LB", "RB", "D-PAD"]),
    (Device::PlayStation, "playstation", ["CIRCLE", "CROSS", "OPTIONS", "SHARE", "TRIANGLE", "SQUARE", "L1", "R1", "D-PAD"]),
    (Device::PlayStation5, "playstation5", ["CIRCLE", "CROSS", "OPTIONS", "CREATE", "TRIANGLE", "SQUARE", "L1", "R1", "D-PAD"]),
    (Device::Nintendo, "nintendo", ["A", "B", "+", "-", "X", "Y", "L", "R", "D-PAD"]),
];
const DIRECTIONS: [&str; 4] = ["LEFT", "RIGHT", "UP", "DOWN"];

impl Device {
    pub fn name(self) -> &'static str {
        DEVICES[self as usize].1
    }

    /// `button` is a number of `button`, without its player, or 14 for the whole cross.
    pub(crate) fn button(self, button: u32) -> &'static str {
        let names = &DEVICES[self as usize].2;
        match button {
            0..4 => DIRECTIONS[button as usize],
            4..12 => names[button as usize - 4],
            CROSS => names[8],
            _ => "",
        }
    }

    pub fn find(name: &str) -> Option<Self> {
        DEVICES.iter().find(|(_, own, _)| *own == name).map(|(device, ..)| *device)
    }

    /// Every name, for a message.
    pub fn names() -> String {
        DEVICES.map(|(_, name, _)| name).join(", ")
    }
}

/// 8 bits for each player, the way a host sends them. An unknown number is a gamepad.
pub fn unpack(devices: u32) -> Devices {
    devices.to_le_bytes().map(|number| DEVICES.get(usize::from(number)).map_or(Device::default(), |(device, ..)| *device))
}

pub fn pack(devices: Devices) -> u32 {
    u32::from_le_bytes(devices.map(|device| device as u8))
}

/// The place in `known` of the best language for somebody who reads `wanted`, their preferred one first: the same one, or the same one from another
/// country. Nothing when there is none.
fn best(known: &[String], wanted: &str) -> Option<usize> {
    let plain = |language: &str| language.trim().replace('_', "-").to_ascii_lowercase();
    let family = |language: &str| plain(language).split('-').next().unwrap_or_default().to_owned();
    wanted.split(',').filter(|one| !one.trim().is_empty()).find_map(|one| {
        known.iter().position(|own| plain(own) == plain(one)).or_else(|| known.iter().position(|own| family(own) == family(one)))
    })
}

impl Console {
    /// Host side, before `init`: the languages of the player, such as `fr-FR,en`. A game that has none of them keeps the first one of its card. Says
    /// whether one was found.
    pub fn insert_language(&mut self, wanted: &str) -> bool {
        let found = best(&self.languages, wanted);
        self.language = found.unwrap_or(0);
        found.is_some()
    }

    /// Host side: what the players hold, before `init` and before each frame.
    pub fn insert_devices(&mut self, devices: Devices) {
        self.devices = devices;
    }

    pub(crate) fn device(&self, player: usize) -> Device {
        self.devices[player]
    }

    /// Host side: the language that the game was given. Empty when its card has none.
    pub fn chosen_language(&self) -> &str {
        self.languages.get(self.language).map_or("", String::as_str)
    }

    /// Always one of the card of the game, the same during the whole game.
    pub fn language(&mut self) -> &str {
        if self.languages.is_empty() {
            self.warn(&format!("language gives an empty text: {CARD} needs a line such as languages=fr,en, the language of the author first"));
        }
        self.chosen_language()
    }

    /// `button` is a number of `button`, or 14 for the whole cross. Never longer than 8 characters.
    pub fn button_name(&mut self, button: i32) -> &'static str {
        self.check_player(button);
        let Ok(button) = u32::try_from(button) else { return "" };
        let (player, button) = (button / PLAYER_BITS, button % PLAYER_BITS);
        let Some(device) = self.devices.get(player as usize) else { return "" };
        match button {
            CLICK if player == 0 => "CLICK",
            RIGHT_CLICK if player == 0 => "R CLICK",
            _ => device.button(button),
        }
    }
}

const _: () = {
    let mut index = 0;
    while index < DEVICES.len() {
        assert!(DEVICES[index].0 as usize == index);
        index += 1;
    }
};

#[cfg(test)]
mod tests {
    use super::*;

    fn console(card: &str) -> Console {
        let mut console = Console::new();
        console.insert_cartridge(std::sync::Arc::new([(CARD.to_owned(), card.as_bytes().to_vec())].into()));
        console
    }

    #[test]
    fn the_best_language_is_one_of_the_game() {
        let mut game = console("languages=fr, en,pt-BR");
        assert_eq!(game.language(), "fr");
        for (wanted, expected) in [("en", "en"), ("en-GB", "en"), ("en_US.UTF-8", "en"), ("de,en", "en"), ("pt-PT,en", "pt-BR"), ("PT-br", "pt-BR"), ("ja", "fr"), ("", "fr"), (" , ,", "fr"), ("é", "fr")] {
            game.insert_language(wanted);
            assert_eq!(game.language(), expected, "{wanted}");
        }
        assert!(game.insert_language("en") && !game.insert_language("ja"));
        assert_eq!(game.take_log(), "");
        let mut game = console("title=x");
        assert!(!game.insert_language("fr"));
        assert_eq!(game.language(), "");
        assert!(game.take_log().contains("languages=fr,en"));
    }

    #[test]
    fn each_player_reads_the_names_of_what_they_hold() {
        let mut game = console("players=3\nmouse=yes");
        assert_eq!([4, 7, 14, 0, 13].map(|button| game.button_name(button)), ["A", "SELECT", "D-PAD", "LEFT", "R CLICK"]);
        game.insert_devices([Device::Keyboard, Device::Xbox, Device::PlayStation, Device::Gamepad]);
        assert_eq!([4, 7, 14, 16 + 4, 32 + 6].map(|button| game.button_name(button)), ["X", "R SHIFT", "ARROWS", "B", "OPTIONS"]);
        assert_eq!(game.take_log(), "");
        for button in [i32::MIN, -1, 15, 16 + 12, 64, i32::MAX] {
            assert_eq!(game.button_name(button), "", "{button}");
        }
        assert_eq!(game.button_name(48 + 4), "A");
        assert!(game.take_log().contains("player 4 has no gamepad"));
    }

    #[test]
    fn every_name_is_short_and_can_be_drawn() {
        for (device, name, names) in DEVICES {
            assert_eq!(Device::find(name), Some(device));
            assert!(names.iter().all(|name| (1..=8).contains(&name.len()) && name.chars().all(|c| crate::font::glyph(c).is_some())), "{name}");
            assert_eq!(unpack(pack([device, Device::Gamepad, Device::Keyboard, device])), [device, Device::Gamepad, Device::Keyboard, device]);
        }
        assert_eq!(unpack(u32::MAX), Devices::default());
    }
}
