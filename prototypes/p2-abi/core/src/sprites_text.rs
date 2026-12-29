//! Text that describes the pictures of a game: every file whose name ends with `sprites.txt`.
//!
//! ```text
//! palette day    000000 1a1c2c f4f4f4 38b764
//! palette night  from=day 3=1f6f50
//! colors  red    0 1 2 12            # pixel 3 shows the color 12
//! colors  hurt   all=2
//!
//! sheet hero       file=assets/sheets/hero.txt   size=16x16
//! anim  hero.walk  frames=0-3  speed=8
//! image hero.jump  frame=4
//! font  title      file=assets/sheets/title.png  size=8x8  chars="ABC"
//!
//! tiles world      "#"=3 "o"=7 "S"=.
//! map   level1     file=assets/maps/level1.txt   sheet=world
//! ```
//!
//! The order of the lines does not matter, except for those of a long palette.
//!
//! A picture file is text (`.` is transparent, 0-9 and a-z are colors 0 to 35), or a PNG that the build tool converted.

use std::collections::HashMap;

/// Every file packed in the cartridge, by its path.
pub type Files = HashMap<String, Vec<u8>>;

/// Start of a converted PNG: then width and height (2 bytes each), and one byte per pixel.
pub const IMAGE_MAGIC: &[u8; 4] = b"FIMG";
/// Colors that the build tool added for the PNG files: number (1 byte) and RGB (3 bytes) for each.
pub const PNG_COLORS: &str = "*png-colors";

pub struct Palette {
    pub name: String,
    pub from: Option<String>,
    pub entries: Vec<(u8, u32)>,
}

pub struct ColorList {
    pub name: String,
    pub table: [u8; 256],
}

/// Pixels of one image, or nothing when all of them are transparent.
pub type Cell = Option<Vec<u8>>;

pub struct Sheet {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
}

/// An `anim` line, or an `image` line: an animation with a single frame.
pub struct Animation {
    /// `SHEET.NAME`
    pub name: String,
    pub sheet: usize,
    pub frames: Vec<usize>,
    /// Images per second.
    pub speed: u32,
    pub looped: bool,
}

pub struct Font {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub glyphs: Vec<(char, Cell)>,
}

/// The image of each character of the maps made with a sheet, or nothing for an empty cell.
pub struct Tiles {
    pub sheet: String,
    pub legend: Vec<(char, Option<usize>)>,
    /// Where it is described, for the messages.
    pub place: String,
}

pub struct Map {
    pub name: String,
    /// The sheet and its tiles may be in another file.
    pub sheet: String,
    pub columns: usize,
    pub rows: usize,
    pub letters: Vec<char>,
    pub file: String,
    /// Where it is described, for the messages.
    pub place: String,
}

#[derive(Default)]
pub struct Pictures {
    pub palettes: Vec<Palette>,
    pub colors: Vec<ColorList>,
    pub sheets: Vec<Sheet>,
    pub animations: Vec<Animation>,
    pub fonts: Vec<Font>,
    pub tiles: Vec<Tiles>,
    pub maps: Vec<Map>,
}

impl Pictures {
    /// Every name with its kind. Two things of the same kind cannot share a name.
    pub fn names(&self) -> Vec<(&'static str, &str)> {
        let mut names: Vec<(&str, &str)> = Vec::new();
        names.extend(self.palettes.iter().map(|p| ("palette", p.name.as_str())));
        names.extend(self.colors.iter().map(|c| ("colors", c.name.as_str())));
        names.extend(self.sheets.iter().map(|s| ("sheet", s.name.as_str())));
        names.extend(self.animations.iter().map(|a| ("animation or image", a.name.as_str())));
        names.extend(self.fonts.iter().map(|f| ("font", f.name.as_str())));
        names.extend(self.tiles.iter().map(|t| ("tiles", t.sheet.as_str())));
        names.extend(self.maps.iter().map(|m| ("map", m.name.as_str())));
        names
    }
}

pub fn is_sprite_file(path: &str) -> bool {
    path.ends_with("sprites.txt")
}

/// One word of a line: `key`, `key=value`, with either side between quotes when needed.
struct Word {
    key: String,
    value: Option<String>,
}

fn words(line: &str) -> Result<Vec<Word>, String> {
    let mut found = Vec::new();
    let mut letters = line.chars().peekable();
    loop {
        while letters.next_if(|c| c.is_whitespace()).is_some() {}
        if letters.peek().is_none_or(|c| *c == '#') {
            return Ok(found);
        }
        let key = part(&mut letters, true)?;
        let value = if letters.next_if_eq(&'=').is_some() { Some(part(&mut letters, false)?) } else { None };
        found.push(Word { key, value });
    }
}

/// One side of a word. Between quotes, `\` protects the next character.
fn part(letters: &mut std::iter::Peekable<std::str::Chars<'_>>, is_key: bool) -> Result<String, String> {
    let mut text = String::new();
    if letters.next_if_eq(&'"').is_none() {
        while let Some(letter) = letters.next_if(|c| !c.is_whitespace() && !(is_key && *c == '=')) {
            text.push(letter);
        }
        return Ok(text);
    }
    loop {
        match letters.next() {
            Some('"') => return Ok(text),
            Some('\\') => text.extend(letters.next()),
            Some(letter) => text.push(letter),
            None => return Err("a quote is not closed".into()),
        }
    }
}

/// Settings of a line, each used once.
struct Settings(Vec<Word>);

impl Settings {
    fn take(&mut self, key: &str) -> Result<Option<String>, String> {
        let Some(position) = self.0.iter().position(|w| w.key == key && w.value.is_some()) else { return Ok(None) };
        let value = self.0.remove(position).value;
        if self.0.iter().any(|w| w.key == key) {
            return Err(format!("{key} is given twice"));
        }
        Ok(value)
    }

    fn need(&mut self, key: &str, example: &str) -> Result<String, String> {
        self.take(key)?.ok_or_else(|| format!("{key}= is missing, for example {key}={example}"))
    }

    fn end(&self, known: &str) -> Result<(), String> {
        match self.0.first() {
            None => Ok(()),
            Some(word) => Err(format!("\"{}\" is not understood here: use {known}", word.key)),
        }
    }
}

fn number(key: &str, value: &str, low: usize, high: usize) -> Result<usize, String> {
    let error = || format!("{key} must be a whole number from {low} to {high}, got \"{value}\"");
    value.parse().ok().filter(|v| (low..=high).contains(v)).ok_or_else(error)
}

fn rgb(value: &str) -> Result<u32, String> {
    let valid = value.len() == 6 && value.bytes().all(|b| b.is_ascii_hexdigit());
    valid.then(|| u32::from_str_radix(value, 16).ok()).flatten().ok_or_else(|| format!("\"{value}\" is not a color: write 6 digits such as 1a1c2c, without #"))
}

fn size(value: &str) -> Result<(usize, usize), String> {
    let parts = value.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
    let valid = |side: usize| (1..=256).contains(&side);
    parts.filter(|(w, h)| valid(*w) && valid(*h)).ok_or_else(|| format!("size must be WIDTHxHEIGHT, from 1x1 to 256x256, got \"{value}\""))
}

/// The place of a sheet and the images that a line of this sheet names.
fn own_sheet<'a>(pictures: &'a Pictures, name: &str) -> Result<(usize, &'a Sheet), String> {
    let (sheet, _) = name.split_once('.').unwrap_or((name, ""));
    let position = pictures.sheets.iter().position(|s| s.name == sheet).ok_or_else(|| format!("no sheet is named \"{sheet}\" in this file"))?;
    Ok((position, &pictures.sheets[position]))
}

/// `0-3`, `0,1,2,1`, or both.
fn frames(value: &str, count: usize, sheet: &str) -> Result<Vec<usize>, String> {
    let mut found = Vec::new();
    for part in value.split(',') {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        let (Ok(first), Ok(last)) = (first.parse::<usize>(), last.parse::<usize>()) else {
            return Err(format!("frames must look like 0-3 or 0,1,2,1, got \"{value}\""));
        };
        if first.max(last) >= count {
            return Err(format!("frame {} does not exist: sheet \"{sheet}\" has {count} images, from 0 to {}", first.max(last), count - 1));
        }
        if first <= last { found.extend(first..=last) } else { found.extend((last..=first).rev()) }
    }
    Ok(found)
}

/// Text of a file, without the byte order mark of some editors.
fn text<'a>(files: &'a Files, path: &str) -> Result<std::borrow::Cow<'a, str>, String> {
    let bytes = files.get(path).ok_or_else(|| format!("the file \"{path}\" is missing: paths start from the folder of the game"))?;
    Ok(String::from_utf8_lossy(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)))
}

fn cell(pixels: Vec<u8>) -> Cell {
    pixels.iter().any(|p| *p != 0).then_some(pixels)
}

/// Cuts a picture file into images, from left to right, then from top to bottom.
fn cut(files: &Files, path: &str, (width, height): (usize, usize)) -> Result<Vec<Cell>, String> {
    if path.ends_with(".png") {
        return cut_png(files, path, (width, height));
    }
    let content = text(files, path)?;
    let mut cells = Vec::new();
    let mut rows: Vec<Vec<u8>> = Vec::new();
    let mut last = 0;
    for (index, line) in content.lines().enumerate() {
        let error = |message: String| format!("{path}:{}: {message}", index + 1);
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            if !rows.is_empty() {
                return Err(error(format!("image {} stops after {} rows, expected {height}", cells.len(), rows.len())));
            }
            continue;
        }
        last = index + 1;
        let mut row = Vec::new();
        for letter in line.chars().filter(|c| !c.is_whitespace()) {
            row.push(match letter {
                '.' => 0,
                '0'..='9' | 'a'..='z' => letter.to_digit(36).unwrap_or(0) as u8,
                _ => return Err(error(format!("\"{letter}\" is not a pixel: use . for transparent, 0-9 and a-z for colors 0 to 35"))),
            });
        }
        if row.len() % width != 0 {
            return Err(error(format!("this row has {} pixels, expected {width} for one image, or a multiple of it for images side by side", row.len())));
        }
        if let Some(first) = rows.first().filter(|first| first.len() != row.len()) {
            return Err(error(format!("this row has {} pixels, the rows above have {}", row.len(), first.len())));
        }
        rows.push(row);
        if rows.len() == height {
            for left in (0..rows[0].len()).step_by(width) {
                cells.push(cell(rows.iter().flat_map(|r| &r[left..left + width]).copied().collect()));
            }
            rows.clear();
        }
    }
    if !rows.is_empty() {
        return Err(format!("{path}:{last}: image {} stops after {} rows, expected {height}", cells.len(), rows.len()));
    }
    if cells.is_empty() {
        return Err(format!("{path}: there is no image in this file"));
    }
    Ok(cells)
}

fn cut_png(files: &Files, path: &str, (width, height): (usize, usize)) -> Result<Vec<Cell>, String> {
    let bytes = files.get(path).ok_or_else(|| format!("the file \"{path}\" is missing: paths start from the folder of the game"))?;
    let read = || {
        let rest = bytes.strip_prefix(IMAGE_MAGIC)?;
        let side = |at: usize| Some(usize::from(u16::from_le_bytes(rest.get(at..at + 2)?.try_into().ok()?)));
        let (w, h) = (side(0)?, side(2)?);
        let pixels = &rest[4..];
        (pixels.len() == w * h).then_some((w, h, pixels))
    };
    let (w, h, pixels) = read().ok_or_else(|| format!("{path}: this PNG was not converted, build the game with the console command"))?;
    if w % width != 0 || h % height != 0 || w == 0 || h == 0 {
        return Err(format!("{path}: a picture of {w}x{h} cannot be cut into images of {width}x{height}"));
    }
    let mut cells = Vec::new();
    for top in (0..h).step_by(height) {
        for left in (0..w).step_by(width) {
            cells.push(cell((top..top + height).flat_map(|y| &pixels[y * w + left..][..width]).copied().collect()));
        }
    }
    Ok(cells)
}

fn read_map(files: &Files, path: &str) -> Result<(usize, usize, Vec<char>), String> {
    let content = text(files, path)?;
    let mut letters = Vec::new();
    let mut columns = 0;
    let mut rows = 0;
    for line in content.trim_end().lines() {
        rows += 1;
        let line: Vec<char> = line.trim_end_matches('\r').chars().collect();
        if rows == 1 {
            columns = line.len();
        }
        if line.len() != columns {
            return Err(format!("{path}:{rows}: this row has {} tiles, the first one has {columns}", line.len()));
        }
        letters.extend(line);
    }
    if !(1..=256).contains(&columns) || !(1..=256).contains(&rows) {
        return Err(format!("{path}: a map has 1 to 256 columns and rows, this one is {columns}x{rows}"));
    }
    Ok((columns, rows, letters))
}

/// Whether a message starts with `FILE:LINE:`.
fn has_line(message: &str) -> bool {
    let place = message.split_once(": ").and_then(|(place, _)| place.rsplit_once(':'));
    place.is_some_and(|(_, line)| !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()))
}

/// Reads a sprite file and every file it needs. Errors start with `FILE:LINE:`.
pub fn parse(path: &str, files: &Files) -> Result<Pictures, String> {
    let content = files.get(path).ok_or_else(|| format!("the file \"{path}\" is not in the cartridge"))?;
    let content = String::from_utf8_lossy(content.strip_prefix(b"\xef\xbb\xbf").unwrap_or(content));
    let mut pictures = Pictures::default();
    let mut others = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let place = format!("{path}:{}", index + 1);
        let found = words(line).map_err(|e| format!("{place}: {e}"))?;
        match found.first().map(|w| w.key.as_str()) {
            None => {}
            // Other lines need the sheets, which may come after them.
            Some("sheet") => read_placed_line(&mut pictures, found, files, &place)?,
            Some(_) => others.push((place, found)),
        }
    }
    for (place, found) in others {
        read_placed_line(&mut pictures, found, files, &place)?;
    }
    Ok(pictures)
}

/// The files that a line names have their own place in the messages.
fn read_placed_line(pictures: &mut Pictures, line: Vec<Word>, files: &Files, place: &str) -> Result<(), String> {
    read_line(pictures, line, files, place).map_err(|message| if has_line(&message) { message } else { format!("{place}: {message}") })
}

fn read_line(pictures: &mut Pictures, mut line: Vec<Word>, files: &Files, place: &str) -> Result<(), String> {
    let kind = line.remove(0).key;
    if !["palette", "colors", "sheet", "anim", "image", "font", "tiles", "map"].contains(&kind.as_str()) {
        return Err(format!("\"{kind}\" is not understood: a line starts with palette, colors, sheet, anim, image, font, tiles or map"));
    }
    let in_sheet = kind == "anim" || kind == "image";
    let simple = |name: &str| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c));
    let valid = |name: &str| if in_sheet { name.split_once('.').is_some_and(|(sheet, own)| simple(sheet) && simple(own)) } else { simple(name) };
    let name = match line.first() {
        Some(word) if word.value.is_none() && valid(&word.key) => line.remove(0).key,
        _ if in_sheet => return Err(format!("{kind} needs the name of its sheet, then its own, such as hero.walk")),
        _ => return Err(format!("{kind} needs a name made of letters, digits, - or _")),
    };
    // Long palettes and long lists of tiles go on with another line of the same name.
    if kind != "palette" && kind != "tiles" && pictures.names().contains(&(kind_name(&kind), &name)) {
        return Err(format!("{kind} \"{name}\" is defined twice"));
    }
    let mut settings = Settings(line);
    match kind.as_str() {
        "palette" => {
            let from = settings.take("from")?;
            let position = pictures.palettes.iter().position(|p| p.name == name).unwrap_or_else(|| {
                pictures.palettes.push(Palette { name: name.clone(), from: None, entries: vec![] });
                pictures.palettes.len() - 1
            });
            let palette = &mut pictures.palettes[position];
            palette.from = from.or(palette.from.take());
            if settings.0.is_empty() && palette.entries.is_empty() && palette.from.is_none() {
                return Err("a palette needs colors such as 1a1c2c f4f4f4, without #".into());
            }
            let mut next = palette.entries.iter().map(|(entry, _)| usize::from(*entry) + 1).max().unwrap_or(0);
            for Word { key, value } in settings.0 {
                let (entry, color) = match value {
                    Some(value) => (number("the entry", &key, 0, 255)?, rgb(&value)?),
                    None => (next, rgb(&key)?),
                };
                if entry > 255 {
                    return Err("a palette has at most 256 colors".into());
                }
                next = entry + 1;
                palette.entries.push((entry as u8, color));
            }
        }
        "colors" => {
            let mut table: [u8; 256] = std::array::from_fn(|i| i as u8);
            if let Some(all) = settings.take("all")? {
                table = [number("all", &all, 0, 255)? as u8; 256];
            }
            for (pixel, Word { key, value }) in settings.0.into_iter().enumerate() {
                let (pixel, color) = match value {
                    Some(value) => (number("the pixel", &key, 1, 255)?, value),
                    None => (pixel, key),
                };
                let color = number("a color", &color, 0, 255)? as u8;
                if pixel == 0 && color != 0 {
                    return Err("the first number is for pixel 0, which stays transparent: write 0".into());
                }
                *table.get_mut(pixel).ok_or("a list has at most 256 colors")? = color;
            }
            table[0] = 0;
            pictures.colors.push(ColorList { name, table });
        }
        "sheet" => {
            let file = settings.need("file", "assets/sheets/hero.txt")?;
            let (width, height) = size(&settings.need("size", "16x16")?)?;
            settings.end("file= and size=")?;
            pictures.sheets.push(Sheet { name, width, height, cells: cut(files, &file, (width, height))? });
        }
        "anim" => {
            let (sheet, Sheet { name: sheet_name, cells, .. }) = own_sheet(pictures, &name)?;
            let frames = frames(&settings.need("frames", "0-3")?, cells.len(), sheet_name)?;
            let speed = settings.take("speed")?.map_or(Ok(10), |v| number("speed", &v, 1, 60))? as u32;
            let looped = match settings.take("loop")?.as_deref() {
                None | Some("yes") => true,
                Some("no") => false,
                _ => return Err("loop must be yes or no".into()),
            };
            settings.end("frames=, speed= (images per second) and loop=")?;
            pictures.animations.push(Animation { name, sheet, frames, speed, looped });
        }
        "image" => {
            let (sheet, Sheet { name: sheet_name, cells, .. }) = own_sheet(pictures, &name)?;
            let frame = settings.need("frame", "4")?;
            let frames = frames(&frame, cells.len(), sheet_name)?;
            if frames.len() != 1 {
                return Err(format!("an image has one frame, got \"{frame}\": use anim for several"));
            }
            settings.end("frame=")?;
            pictures.animations.push(Animation { name, sheet, frames, speed: 1, looped: false });
        }
        "font" => {
            let file = settings.need("file", "assets/sheets/title.txt")?;
            let (width, height) = size(&settings.need("size", "8x8")?)?;
            let chars: Vec<char> = settings.need("chars", "\"ABC\"")?.chars().collect();
            settings.end("file=, size= and chars=")?;
            let cells = cut(files, &file, (width, height))?;
            if let Some(double) = chars.iter().enumerate().find(|(i, c)| chars[..*i].contains(c)) {
                return Err(format!("chars has \"{}\" twice", double.1));
            }
            let used = cells.iter().rposition(Option::is_some).map_or(0, |last| last + 1);
            if chars.len() > cells.len() || used > chars.len() {
                return Err(format!("chars has {} characters, but {file} has {used} images", chars.len()));
            }
            pictures.fonts.push(Font { name, width, height, glyphs: chars.into_iter().zip(cells).collect() });
        }
        "tiles" => {
            let position = pictures.tiles.iter().position(|t| t.sheet == name).unwrap_or_else(|| {
                pictures.tiles.push(Tiles { sheet: name, legend: vec![], place: place.into() });
                pictures.tiles.len() - 1
            });
            let legend = &mut pictures.tiles[position].legend;
            for Word { key, value } in settings.0 {
                let mut letters = key.chars();
                let (Some(letter), None, Some(value)) = (letters.next(), letters.next(), value) else {
                    return Err(format!("\"{key}\" is not understood here: use a character and its image, such as \"o\"=7, or \"o\"=. for an empty cell"));
                };
                if legend.iter().any(|(known, _)| *known == letter) {
                    return Err(format!("tile \"{letter}\" is given twice"));
                }
                legend.push((letter, if value == "." { None } else { Some(number("a tile", &value, 0, 65535)?) }));
            }
        }
        _ => {
            let file = settings.need("file", "assets/maps/level1.txt")?;
            let sheet = settings.need("sheet", "world")?;
            settings.end("file= and sheet=. The images of its characters are on a line of their own, such as tiles world \"#\"=3")?;
            let (columns, rows, letters) = read_map(files, &file)?;
            pictures.maps.push(Map { name, sheet, columns, rows, letters, file, place: place.into() });
        }
    }
    Ok(())
}

fn kind_name(kind: &str) -> &'static str {
    match kind {
        "colors" => "colors",
        "sheet" => "sheet",
        "anim" | "image" => "animation or image",
        "font" => "font",
        "map" => "map",
        _ => "palette",
    }
}

/// Entries of a palette, with those of the palette it comes from.
pub fn palette_entries<'a>(name: &str, find: &dyn Fn(&str) -> Option<&'a Palette>) -> Result<Vec<(u8, u32)>, String> {
    let mut chain = Vec::new();
    let mut next = Some(name);
    while let Some(name) = next {
        let palette = find(name).ok_or_else(|| format!("no palette is named \"{name}\""))?;
        if chain.len() == 16 {
            return Err(format!("palette \"{name}\" comes from itself"));
        }
        chain.push(palette);
        next = palette.from.as_deref();
    }
    Ok(chain.iter().rev().flat_map(|p| p.entries.iter().copied()).collect())
}

/// The sprite files of a game: `sprites.txt` first, then by name.
pub fn sprite_files(files: &Files) -> Vec<&str> {
    let mut found: Vec<&str> = files.keys().map(String::as_str).filter(|f| is_sprite_file(f)).collect();
    found.sort_by_key(|f| (*f != "sprites.txt", *f));
    found
}

/// The image of each cell of a map in its sheet, or nothing when the cell is empty. Checks everything on the way.
pub fn map_images(map: &Map, sheet: &Sheet, tiles: Option<&Tiles>) -> Result<Vec<Option<usize>>, String> {
    let (place, name, count) = (&map.place, &sheet.name, sheet.cells.len());
    if sheet.width != sheet.height || ![8, 16].contains(&sheet.width) {
        return Err(format!("{place}: the tiles of a map are 8x8 or 16x16, sheet \"{name}\" has images of {}x{}", sheet.width, sheet.height));
    }
    let tiles = tiles.ok_or_else(|| format!("{place}: a line must give the images of the characters, such as tiles {name} \"#\"=3 \"o\"=7"))?;
    if let Some((_, Some(tile))) = tiles.legend.iter().find(|(_, tile)| tile.is_some_and(|t| t >= count)) {
        return Err(format!("{}: tile {tile} does not exist: sheet \"{name}\" has {count} images, from 0 to {}", tiles.place, count - 1));
    }
    let image = |(position, letter): (usize, &char)| match tiles.legend.iter().find(|(known, _)| known == letter) {
        Some((_, tile)) => Ok(*tile),
        None if *letter == '.' => Ok(None),
        None => Err(format!("{}:{}: \"{letter}\" is not a tile: add \"{letter}\"=NUMBER to the line tiles {name}, or use . for an empty cell", map.file, position / map.columns + 1)),
    };
    map.letters.iter().enumerate().map(image).collect()
}

/// Checks every sprite file of a game together, loaded or not.
pub fn check_game(files: &Files) -> Result<(), String> {
    let parsed = sprite_files(files).into_iter().map(|f| Ok((f, parse(f, files)?))).collect::<Result<Vec<_>, String>>()?;
    let mut known: HashMap<(&str, &str), &str> = HashMap::new();
    for (file, pictures) in &parsed {
        for name in pictures.names() {
            if let Some(other) = known.insert(name, file) {
                return Err(format!("{file}: {} \"{}\" is already defined in {other}", name.0, name.1));
            }
        }
    }
    let palettes = || parsed.iter().flat_map(|(_, p)| &p.palettes);
    for (file, pictures) in &parsed {
        for palette in &pictures.palettes {
            palette_entries(&palette.name, &|name| palettes().find(|p| p.name == name)).map_err(|e| format!("{file}: {e}"))?;
        }
        for map in &pictures.maps {
            let sheet = parsed.iter().flat_map(|(_, p)| &p.sheets).find(|s| s.name == map.sheet);
            let sheet = sheet.ok_or_else(|| format!("{}: no sheet is named \"{}\"", map.place, map.sheet))?;
            map_images(map, sheet, parsed.iter().flat_map(|(_, p)| &p.tiles).find(|t| t.sheet == map.sheet))?;
        }
        for tiles in &pictures.tiles {
            if !parsed.iter().any(|(_, p)| p.sheets.iter().any(|s| s.name == tiles.sheet)) {
                return Err(format!("{}: no sheet is named \"{}\"", tiles.place, tiles.sheet));
            }
        }
    }
    Ok(())
}

/// Files named by the `file=` settings of a sprite file, wrong lines aside.
pub fn named_files(content: &str) -> Vec<String> {
    let lines = content.lines().filter_map(|line| words(line).ok());
    lines.flatten().filter(|w| w.key == "file").filter_map(|w| w.value).collect()
}

/// Palettes of a sprite file, without reading any other file. Wrong lines are for `check_game`.
pub fn palettes(content: &str) -> Vec<Palette> {
    let mut pictures = Pictures::default();
    for line in content.lines().filter_map(|line| words(line).ok()).filter(|w| w.first().is_some_and(|w| w.key == "palette")) {
        let _ = read_line(&mut pictures, line, &Files::new(), "");
    }
    pictures.palettes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &[(&str, &str)]) -> Files {
        list.iter().map(|(name, content)| ((*name).into(), content.as_bytes().to_vec())).collect()
    }

    const DOTS: &str = "# first\n1. .2\n.. ..\n\n..\n3.\n";

    #[test]
    fn sheets_are_cut_in_reading_order() {
        let files = files(&[
            ("sprites.txt", "anim dots.all frames=2-0,1 speed=30 loop=no # comment\nsheet dots file=dots.txt size=2x2\nimage dots.last frame=2"),
            ("dots.txt", DOTS),
        ]);
        let pictures = parse("sprites.txt", &files).unwrap();
        assert_eq!(pictures.sheets[0].cells, [Some(vec![1, 0, 0, 0]), Some(vec![0, 2, 0, 0]), Some(vec![0, 0, 3, 0])]);
        let animation = &pictures.animations[0];
        assert_eq!((animation.name.as_str(), &animation.frames[..], animation.speed, animation.looped), ("dots.all", &[2, 1, 0, 1][..], 30, false));
        assert_eq!((pictures.animations[1].name.as_str(), &pictures.animations[1].frames[..]), ("dots.last", &[2][..]));
    }

    #[test]
    fn colors_palettes_fonts_and_maps() {
        let files = files(&[
            ("sprites.txt", "palette day 000000 111111\npalette day 222222\npalette night from=day 1=010101\n\
                colors red 0 5 6 9=7\ncolors white all=2\n\
                font f file=dots.txt size=2x2 chars=\"#\\\" \"\nmap m file=m.txt sheet=dots\n\
                sheet dots file=big.txt size=8x8\ntiles dots \"#\"=1\ntiles dots \"=\"=0 \"S\"=."),
            ("big.txt", &("1".repeat(64) + &"2".repeat(64)).as_bytes().chunks(8).map(|r| std::str::from_utf8(r).unwrap()).collect::<Vec<_>>().join("\n")),
            ("dots.txt", "1. .2\n.. ..\n\n..\n..\n"),
            ("m.txt", "#.=\nS..\n"),
        ]);
        let pictures = parse("sprites.txt", &files).unwrap();
        let night = palette_entries("night", &|name| pictures.palettes.iter().find(|p| p.name == name)).unwrap();
        assert_eq!(night, [(0, 0), (1, 0x111111), (2, 0x222222), (1, 0x010101)]);
        assert_eq!(pictures.colors[0].table[..4], [0, 5, 6, 3]);
        assert_eq!((pictures.colors[0].table[9], pictures.colors[1].table[0], pictures.colors[1].table[200]), (7, 0, 2));
        assert_eq!(pictures.fonts[0].glyphs.iter().map(|g| g.0).collect::<String>(), "#\" ");
        let cells = map_images(&pictures.maps[0], &pictures.sheets[0], pictures.tiles.first()).unwrap();
        assert_eq!(cells, [Some(1), None, Some(0), None, None, None]);
        assert_eq!(check_game(&files), Ok(()));
        assert_eq!((pictures.maps[0].columns, pictures.maps[0].rows), (3, 2));
    }

    #[test]
    fn mistakes_name_their_file_and_line() {
        for (sprites, dots, expected) in [
            ("\nshet a", DOTS, "sprites.txt:2: \"shet\" is not understood"),
            ("sheet a size=2x2", DOTS, "sprites.txt:1: file= is missing"),
            ("sheet a file=no.txt size=2x2", DOTS, "sprites.txt:1: the file \"no.txt\" is missing"),
            ("sheet a file=dots.txt size=2", DOTS, "sprites.txt:1: size must be"),
            ("sheet a file=dots.txt size=2x2 sped=3", DOTS, "sprites.txt:1: \"sped\" is not understood"),
            ("sheet a file=dots.txt size=3x2", DOTS, "dots.txt:2: this row has 4 pixels, expected 3"),
            ("sheet a file=dots.txt size=2x2", "12\n\n34", "dots.txt:2: image 0 stops after 1 rows, expected 2"),
            ("sheet a file=dots.txt size=2x2", "12\n34\n56", "dots.txt:3: image 1 stops after 1 rows"),
            ("sheet a file=dots.txt size=2x2", "12\nA4", "dots.txt:2: \"A\" is not a pixel"),
            ("anim b frames=0", DOTS, "sprites.txt:1: anim needs the name of its sheet, then its own"),
            ("image a.b frame=0", DOTS, "sprites.txt:1: no sheet is named \"a\" in this file"),
            ("sheet a file=dots.txt size=2x2\nimage a.b frame=0-1", DOTS, "sprites.txt:2: an image has one frame"),
            ("sheet a file=dots.txt size=2x2\nimage a.b frame=0\nanim a.b frames=0", DOTS, "sprites.txt:3: anim \"a.b\" is defined twice"),
            ("tiles a \"#\"=1", DOTS, "sprites.txt:1: no sheet is named \"a\""),
            ("tiles a \"#\"=1 \"#\"=2", DOTS, "tile \"#\" is given twice"),
            ("sheet a file=dots.txt size=2x2\nanim a.b frames=0-3", DOTS, "sprites.txt:2: frame 3 does not exist: sheet \"a\" has 3 images"),
            ("sheet a file=dots.txt size=2x2\nsheet a file=dots.txt size=2x2", DOTS, "sprites.txt:2: sheet \"a\" is defined twice"),
            ("palette a #000000", DOTS, "without #"),
            ("palette a 12", DOTS, "\"12\" is not a color"),
            ("palette a from=b", DOTS, "no palette is named \"b\""),
            ("palette a from=a", DOTS, "comes from itself"),
            ("colors a 3", DOTS, "pixel 0"),
            ("font a file=dots.txt size=2x2 chars=\"AB\"", DOTS, "chars has 2 characters, but dots.txt has 3"),
            ("font a file=dots.txt size=2x2 chars=\"AB", DOTS, "a quote is not closed"),
            ("map a file=dots.txt sheet=b \"#\"=1", "..", "sprites.txt:1: \"#\" is not understood here: use file= and sheet=. The images"),
            ("sheet b file=tile.txt size=8x8\nmap a file=dots.txt sheet=b", "..\n..", "sprites.txt:2: a line must give the images"),
            ("sheet b file=tile.txt size=8x8\ntiles b \".\"=0\nmap a file=dots.txt sheet=b", "..\n.x", "dots.txt:2: \"x\" is not a tile"),
            ("sheet b file=tile.txt size=8x8\ntiles b \"x\"=1\nmap a file=dots.txt sheet=b", "..\n.x", "sprites.txt:2: tile 1 does not exist"),
            ("map a file=dots.txt sheet=b", "..\n.", "dots.txt:2: this row has 1 tiles"),
            ("map a file=dots.txt sheet=b", "..", "sprites.txt:1: no sheet is named \"b\""),
        ] {
            let error = check_game(&files(&[("sprites.txt", sprites), ("dots.txt", dots), ("tile.txt", &"11111111\n".repeat(8))])).unwrap_err();
            assert!(error.contains(expected), "{sprites:?} says {error:?}");
        }
        let twice = files(&[("sprites.txt", "colors a 0"), ("level1.sprites.txt", "colors a 0")]);
        assert_eq!(check_game(&twice).unwrap_err(), "level1.sprites.txt: colors \"a\" is already defined in sprites.txt");
    }
}
