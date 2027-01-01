//! Colors, letters and shapes of the menus. The rules, and why, are in `.claude/skills/console-style`.

use crate::{Console, HEIGHT, WIDTH, font};

pub const INK: i32 = 1;
pub const NIGHT: i32 = 2;
pub const SLATE: i32 = 3;
pub const MIST: i32 = 4;
pub const WHITE: i32 = 5;
pub const YELLOW: i32 = 6;
pub const RED: i32 = 7;
pub const GREEN: i32 = 8;
pub const BLUE: i32 = 9;
const COLORS: [i32; 9] = [0x1a1c2c, 0x29304a, 0x4a5578, 0xa9b4cc, 0xf4f4f4, 0xffcd75, 0xef5a4c, 0x38b764, 0x41a6f6];
/// The four lights of the start, always in this order.
pub const LIGHTS: [i32; 4] = [GREEN, YELLOW, RED, BLUE];

/// Light, middle and dark plastic of the cartridges. Never yellow, the color of what is selected.
const PLASTICS: [[i32; 3]; 6] = [
    [0xff9a86, 0xef5a4c, 0xa82c34], [0x8ee090, 0x38b764, 0x1f7a4a], [0x9cd4ff, 0x41a6f6, 0x2b6cb0],
    [0xffc080, 0xf08a3c, 0xa85420], [0xa090f0, 0x5c48b0, 0x352868], [0x7d8bb0, 0x4a5578, 0x333b58],
];
const PLASTIC: i32 = 10;
/// The letters of the name: 8 steps down, then their edge and their shadow.
pub const NAME: i32 = 13;
const NAME_TOP: i32 = 0xffe8b8;
const NAME_BOTTOM: i32 = 0xffcd75;

/// Those of a cover, after the ones of the style.
pub const COVER: i32 = 40;
pub const COVER_COLORS: usize = 216;

pub const FOOTER: i32 = 226;
/// Height of a line that can be selected.
pub const LINE: i32 = 18;

/// A place on the screen: x, y, width and height.
pub type Area = (i32, i32, i32, i32);

pub fn load(console: &mut Console) {
    for (index, rgb) in (INK..).zip(COLORS) {
        console.set_color(index, rgb);
    }
    for step in 0..8 {
        let channel = |shift: i32| {
            let (top, bottom) = (NAME_TOP >> shift & 255, NAME_BOTTOM >> shift & 255);
            (top + (bottom - top) * step / 7) << shift
        };
        console.set_color(NAME + step, channel(16) | channel(8) | channel(0));
    }
    console.set_color(NAME + 8, COLORS[WHITE as usize - 1]);
    console.set_color(NAME + 9, COLORS[NIGHT as usize - 1]);
}

pub fn wide(text: &str, zoom: i32) -> i32 {
    text.chars().count() as i32 * font::ADVANCE as i32 * zoom - zoom
}

pub fn write(console: &mut Console, text: &str, x: i32, y: i32, color: i32, zoom: i32) {
    // The names come from anywhere: a question mark is easier to read than a block.
    let text: String = text.chars().map(|c| if font::glyph(c).is_some() { c } else { '?' }).collect();
    console.text_full(text.as_bytes(), x, y, color, -1, zoom, -1);
}

pub fn write_middle(console: &mut Console, text: &str, x: i32, y: i32, color: i32, zoom: i32) {
    write(console, text, x - wide(text, zoom) / 2, y, color, zoom);
}

/// The text of a game in capitals, and its zoom: 2 when it fits in this width, or else 1, and its end is cut when it is still too long.
pub fn fit(text: &str, width: i32) -> (String, i32) {
    let text = text.to_uppercase();
    if wide(&text, 2) <= width {
        return (text, 2);
    }
    (cut(&text, width), 1)
}

/// At the smallest size.
pub fn cut(text: &str, width: i32) -> String {
    if wide(text, 1) <= width {
        return text.to_owned();
    }
    let most = (width + 1) as usize / font::ADVANCE;
    text.chars().take(most.saturating_sub(2)).collect::<String>().trim_end().to_owned() + ".."
}

/// Cut between words, at the smallest size.
pub fn paragraph(console: &mut Console, text: &str, (x, y, width, height): Area, color: i32) {
    let (mut line, mut top) = (String::new(), y);
    for word in text.split_whitespace().chain([""]) {
        if !line.is_empty() && (word.is_empty() || wide(&line, 1) + wide(word, 1) + 5 > width) {
            write(console, &cut(&line, width), x, top, color, 1);
            line.clear();
            top += 9;
        }
        if top + 5 > y + height {
            return;
        }
        line += if line.is_empty() { "" } else { " " };
        line += word;
    }
}

/// A box with its corners cut by 2 pixels.
pub fn panel(console: &mut Console, (x, y, w, h): Area, fill: i32, border: i32) {
    for (x, y, w, h, color) in [
        (x + 2, y, w - 4, h, border), (x, y + 2, w, h - 4, border), (x + 1, y + 1, w - 2, h - 2, border), (x + 2, y + 1, w - 4, h - 2, fill), (x + 1, y + 2, w - 2, h - 4, fill),
    ] {
        console.rect(x, y, w, h, color);
    }
}

/// Around a picture, outside of it.
pub fn frame(console: &mut Console, (x, y, w, h): Area, color: i32) {
    for (x, y, w, h) in [(x - 1, y - 1, w + 2, 1), (x - 1, y + h, w + 2, 1), (x - 1, y, 1, h), (x + w, y, 1, h)] {
        console.rect(x, y, w, h, color);
    }
}

pub fn lights(console: &mut Console, x: i32, y: i32) {
    for (index, color) in (0..).zip(LIGHTS) {
        console.rect(x + index * 10, y, 6, 6, color);
    }
}

pub fn empty(console: &mut Console) {
    console.draw_to(0);
    console.clear(INK);
}

pub fn header(console: &mut Console, title: &str, detail: &str) {
    write(console, title, 8, 8, WHITE, 2);
    write(console, detail, WIDTH as i32 - 8 - wide(detail, 1), 12, MIST, 1);
}

/// The last line: the buttons that do something here, with the names that they have on what the player holds.
pub fn footer(console: &mut Console, hints: &[(&str, &str)]) {
    console.rect(0, FOOTER, WIDTH as i32, HEIGHT as i32 - FOOTER, INK);
    let mut x = 8;
    for (button, does) in hints {
        let color = match *button {
            "A" => RED,
            "B" => YELLOW,
            _ => SLATE,
        };
        let button = match *button {
            "A" => console.button_name(4),
            "B" => console.button_name(5),
            other => other,
        };
        let width = wide(button, 1) + 6;
        panel(console, (x, FOOTER + 2, width, 10), color, color);
        write(console, button, x + 3, FOOTER + 5, if color == SLATE { WHITE } else { INK }, 1);
        write(console, does, x + width + 4, FOOTER + 5, MIST, 1);
        x += width + 14 + wide(does, 1);
    }
}

/// Something that can be selected: a yellow bar when it is.
pub fn line(console: &mut Console, text: &str, area: Area, chosen: bool) {
    if chosen {
        panel(console, area, YELLOW, YELLOW);
    }
    let (text, zoom) = fit(text, area.2 - 16);
    write(console, &text, area.0 + 8, area.1 + if zoom == 2 { 5 } else { 7 }, if chosen { INK } else { WHITE }, zoom);
}

/// In place of a cover: the name of the game on the color of its cartridge, always the same one.
pub fn label(console: &mut Console, title: &str, (x, y, w, h): Area) {
    let plastic = crate::fnv(title.bytes()) % PLASTICS.len() as u64;
    for (index, rgb) in (PLASTIC..).zip(PLASTICS[plastic as usize]) {
        console.set_color(index, rgb);
    }
    console.rect(x, y, w, h, PLASTIC + 1);
    console.rect(x, y, w, 2, PLASTIC);
    console.rect(x, y + h - 2, w, 2, PLASTIC + 2);
    let mut lines: Vec<String> = Vec::new();
    for word in title.to_uppercase().split_whitespace() {
        match lines.last_mut() {
            Some(line) if wide(line, 2) + wide(word, 2) + 10 <= w - 16 => *line += &format!(" {word}"),
            _ => lines.push(word.into()),
        }
    }
    lines.truncate(6);
    let top = y + (h - lines.len() as i32 * 14 + 4) / 2;
    for (index, line) in (0..).zip(lines) {
        let (line, zoom) = fit(&line, w - 16);
        write_middle(console, &line, x + w / 2, top + index * 14, WHITE, zoom);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_becomes_small_then_cut() {
        assert_eq!(fit("Lantern Keep", 116), ("LANTERN KEEP".into(), 2));
        assert_eq!(fit("A name that is long", 116), ("A NAME THAT IS LONG".into(), 1));
        let (text, zoom) = fit(&"long ".repeat(20), 116);
        assert!(zoom == 1 && text.ends_with("..") && wide(&text, 1) <= 116, "{text}");
        assert_eq!(cut("", 116), "");
    }
}
