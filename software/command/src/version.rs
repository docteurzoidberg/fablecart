//! Which version of the console made a cartridge, and what to say when this one cannot play it.

use console_core::{card::MADE_WITH, resources};
use std::cmp::Ordering;

pub const OWN: &str = env!("CARGO_PKG_VERSION");

/// Nothing for a cartridge made without the command, such as the small games of the tests.
pub fn made_with(cart: &[u8]) -> Option<String> {
    let version = String::from_utf8(resources(cart).remove(MADE_WITH)?).ok()?;
    // It is shown to the player, and anyone can write anything in a file.
    is_version(&version).then_some(version)
}

/// Three plain numbers: a version is also the name of a folder.
pub fn is_version(text: &str) -> bool {
    parts(text).len() == 3 && text.len() <= 20 && text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

/// `0.10.2` becomes [0, 10, 2], and nothing when it is not a version.
fn parts(version: &str) -> Vec<u32> {
    version.split('.').map(|part| part.parse().ok()).collect::<Option<_>>().unwrap_or_default()
}

pub fn compare(first: &str, second: &str) -> Ordering {
    parts(first).cmp(&parts(second))
}

/// Added to the error of a cartridge that another version made.
pub fn advice(made: &str) -> Option<String> {
    let start = format!("This cartridge was made with Fablecart {made}, and this console is {OWN}");
    match compare(made, OWN) {
        Ordering::Greater => Some(format!("{start}: a later console may play it")),
        Ordering::Less => Some(format!("{start}: an older console may play it")),
        Ordering::Equal => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A module with one custom section, whose sizes fit in one byte.
    fn cart(name: &str, content: &str) -> Vec<u8> {
        let body = [&[name.len() as u8], name.as_bytes(), content.as_bytes()].concat();
        [b"\0asm\x01\0\0\0\0".as_slice(), &[body.len() as u8], &body].concat()
    }

    #[test]
    fn a_cartridge_tells_its_version() {
        assert_eq!(made_with(&cart("res:*console", "0.10.2")).as_deref(), Some("0.10.2"));
        for wrong in ["", "1.2", "1.2.x", "1.2.3.4", "0.1.0 run this command"] {
            assert_eq!(made_with(&cart("res:*console", wrong)), None, "{wrong}");
        }
        assert_eq!(made_with(&cart("res:a.txt", "0.1.0")), None);
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        assert_eq!(compare("0.10.0", "0.9.9"), Ordering::Greater);
        assert!(advice("99.0.0").unwrap().contains("a later console"));
        assert!(advice("0.0.1").unwrap().contains("an older console"));
        assert_eq!(advice(OWN), None);
    }
}
