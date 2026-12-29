//! Tiny font: letters of 3x5 pixels, accents above them, tails below.

pub const WIDTH: usize = 3;
pub const ADVANCE: usize = 4;
/// Lines above the letter, for the accents.
pub const ABOVE: usize = 2;
const HEIGHT: usize = 5;
const TAIL: usize = ABOVE + HEIGHT;

/// Lines from top to bottom, 3 bits each. The letter starts at line `ABOVE`.
pub type Glyph = [u8; TAIL + 1];

#[derive(Clone, Copy)]
enum Accent {
    Acute,
    Grave,
    Circumflex,
    Diaeresis,
    Tilde,
    Ring,
    Cedilla,
}

/// Accented characters, each with its letter.
#[rustfmt::skip]
const ACCENTED: [(Accent, &[(char, char)]); 7] = [
    (Accent::Acute, &[('Á', 'A'), ('É', 'E'), ('Í', 'I'), ('Ó', 'O'), ('Ú', 'U'), ('Ý', 'Y'), ('á', 'a'), ('é', 'e'), ('í', 'i'), ('ó', 'o'), ('ú', 'u'), ('ý', 'y')]),
    (Accent::Grave, &[('À', 'A'), ('È', 'E'), ('Ì', 'I'), ('Ò', 'O'), ('Ù', 'U'), ('à', 'a'), ('è', 'e'), ('ì', 'i'), ('ò', 'o'), ('ù', 'u')]),
    (Accent::Circumflex, &[('Â', 'A'), ('Ê', 'E'), ('Î', 'I'), ('Ô', 'O'), ('Û', 'U'), ('â', 'a'), ('ê', 'e'), ('î', 'i'), ('ô', 'o'), ('û', 'u')]),
    (Accent::Diaeresis, &[('Ä', 'A'), ('Ë', 'E'), ('Ï', 'I'), ('Ö', 'O'), ('Ü', 'U'), ('Ÿ', 'Y'), ('ä', 'a'), ('ë', 'e'), ('ï', 'i'), ('ö', 'o'), ('ü', 'u'), ('ÿ', 'y')]),
    (Accent::Tilde, &[('Ã', 'A'), ('Ñ', 'N'), ('Õ', 'O'), ('ã', 'a'), ('ñ', 'n'), ('õ', 'o')]),
    (Accent::Ring, &[('Å', 'A'), ('å', 'a')]),
    (Accent::Cedilla, &[('Ç', 'C'), ('ç', 'c')]),
];

/// Picture of a character, or `None` when the font does not have it.
pub fn glyph(character: char) -> Option<Glyph> {
    if let Some(letter) = letter(character) {
        return Some(with_tail(character, letter));
    }
    ACCENTED.iter().find_map(|(accent, pairs)| {
        let (_, base) = pairs.iter().find(|(accented, _)| *accented == character)?;
        Some(accented(*base, *accent, with_tail(*base, letter(*base)?)))
    })
}

/// Shown in place of a character that the font does not have.
pub const MISSING: Glyph = [0, 0, 7, 7, 7, 7, 7, 0];

fn with_tail(character: char, letter: [u8; HEIGHT]) -> Glyph {
    let mut glyph = [0; TAIL + 1];
    glyph[ABOVE..TAIL].copy_from_slice(&letter);
    glyph[TAIL] = match character {
        'g' | 'j' | 'y' => 6,
        'p' => 4,
        'q' => 1,
        _ => 0,
    };
    glyph
}

fn accented(base: char, accent: Accent, mut glyph: Glyph) -> Glyph {
    // Small letters leave their first line empty; capitals touch the accent.
    let small = base.is_ascii_lowercase();
    match base {
        // The accent takes the place of the dot.
        'i' => glyph[ABOVE..ABOVE + 2].copy_from_slice(&[0, 2]),
        // Square, otherwise it looks like an 8.
        'O' => (glyph[ABOVE], glyph[TAIL - 1]) = (7, 7),
        _ => {}
    }
    let lines = match (accent, small) {
        (Accent::Acute, _) => [1, 2],
        (Accent::Grave, _) => [4, 2],
        (Accent::Circumflex, _) => [2, 5],
        (Accent::Diaeresis, true) => [0, 5],
        (Accent::Diaeresis, false) => [5, 0],
        (Accent::Tilde, true) => [3, 6],
        (Accent::Tilde, false) => [7, 0],
        (Accent::Ring, true) => {
            glyph[ABOVE] = 2;
            [2, 5]
        }
        (Accent::Ring, false) => [2, 0],
        (Accent::Cedilla, _) => {
            glyph[TAIL] = 2;
            [0, 0]
        }
    };
    glyph[..ABOVE].copy_from_slice(&lines);
    glyph
}

fn letter(character: char) -> Option<[u8; HEIGHT]> {
    Some(match character {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 7, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        'a' => [0, 6, 3, 5, 7],
        'b' => [4, 6, 5, 5, 6],
        'c' => [0, 3, 4, 4, 3],
        'd' => [1, 3, 5, 5, 3],
        'e' => [0, 2, 5, 6, 3],
        'f' => [1, 2, 7, 2, 2],
        'g' => [0, 3, 5, 5, 3],
        'h' => [4, 6, 5, 5, 5],
        'i' => [2, 0, 2, 2, 2],
        'j' => [1, 0, 1, 1, 1],
        'k' => [4, 5, 6, 5, 5],
        'l' => [6, 2, 2, 2, 1],
        'm' => [0, 7, 7, 5, 5],
        'n' => [0, 6, 5, 5, 5],
        'o' => [0, 2, 5, 5, 2],
        'p' => [0, 6, 5, 5, 6],
        'q' => [0, 3, 5, 5, 3],
        'r' => [0, 3, 4, 4, 4],
        's' => [0, 3, 4, 1, 6],
        't' => [2, 7, 2, 2, 1],
        'u' => [0, 5, 5, 5, 3],
        'v' => [0, 5, 5, 5, 2],
        'w' => [0, 5, 5, 7, 7],
        'x' => [0, 5, 2, 2, 5],
        'y' => [0, 5, 5, 5, 3],
        'z' => [0, 7, 1, 4, 7],
        'Æ' => [3, 6, 7, 6, 7],
        'Œ' => [3, 6, 7, 6, 3],
        'Ø' => [3, 5, 5, 5, 6],
        'æ' => [0, 6, 3, 6, 7],
        'œ' => [0, 3, 7, 6, 3],
        'ø' => [0, 3, 5, 5, 6],
        'ß' => [2, 5, 6, 5, 6],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 3, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 1, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        '.' => [0, 0, 0, 0, 2],
        ':' => [0, 2, 0, 2, 0],
        '-' => [0, 0, 7, 0, 0],
        '!' => [2, 2, 2, 0, 2],
        '/' => [1, 1, 2, 4, 4],
        '?' => [6, 1, 2, 0, 2],
        ',' => [0, 0, 0, 2, 4],
        '+' => [0, 2, 7, 2, 0],
        '(' => [1, 2, 2, 2, 1],
        ')' => [4, 2, 2, 2, 4],
        '\'' | '’' => [2, 2, 0, 0, 0],
        '%' => [5, 1, 2, 4, 5],
        '¿' => [2, 0, 2, 4, 3],
        '¡' => [2, 0, 2, 2, 2],
        '«' => [0, 3, 6, 3, 0],
        '»' => [0, 6, 3, 6, 0],
        '…' => [0, 0, 0, 0, 5],
        ';' => [0, 2, 0, 2, 4],
        '"' | '“' | '”' => [5, 5, 0, 0, 0],
        // No-break spaces included.
        ' ' | '\u{a0}' | '\u{202f}' => [0; 5],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn every_letter_has_its_own_picture() {
        let accented = ACCENTED.iter().flat_map(|(_, pairs)| pairs.iter().map(|(character, _)| *character));
        let mut seen = HashMap::new();
        for character in ('A'..='Z').chain('a'..='z').chain("ÆŒØæœøß".chars()).chain(accented) {
            let picture = glyph(character).unwrap_or_else(|| panic!("{character} is missing"));
            assert!(picture.iter().all(|line| *line < 8), "{character} is too wide");
            if let Some(other) = seen.insert(picture, character) {
                panic!("{character} looks like {other}");
            }
        }
        assert_eq!(glyph('中'), None);
    }
}
