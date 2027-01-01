//! Text that describes the pictures of a game: every file whose name ends with `sprites.txt`.
//!
//! ```text
//! palette day    000000 1a1c2c f4f4f4 38b764
//! palette day    navy=65:16203a 80=shades(e83c3c)
//! palette night  from=day tint=60688a 3=1f6f50
//! colors  red    0 1 2 12            # pixel 3 shows the color 12
//! colors  hurt   all=navy
//!
//! sheet hero       file=assets/sheets/hero.txt   size=16x16
//! anim  hero.walk  frames=0-3  speed=8
//! image hero.jump  frame=4
//! font  title      file=assets/sheets/title.png  size=8x8  chars="ABC"
//!
//! sheet hud        file=assets/sheets/hud.png    # images of any size
//! image hud.heart  at=0,0  size=7x6
//!
//! tiles world      "#"=3 "o"=world.stone "S"=.
//! materials ship   r=80 y=navy        # first of the 8 colors of each letter
//! model drone      file=assets/models/drone.txt  size=9x5  materials=ship
//! model gift       file=assets/models/gift.txt   size=7x7  materials=ship  view=front  depth=3
//!
//! texture grass    top=blocks.grass  side=blocks.turf   # covers the cubes of this color in a landscape
//!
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

/// Entry of each named color of a game: a name means the same entry in every palette.
pub type ColorNames = HashMap<String, u8>;

pub struct Palette {
    pub name: String,
    pub from: Option<String>,
    /// Multiplies what comes from the other palette, before the entries of this one.
    pub tint: Option<u32>,
    pub entries: Vec<(u8, u32)>,
}

/// A color that has a name in a palette.
pub struct NamedColor {
    pub name: String,
    pub entry: u8,
}

pub struct ColorList {
    pub name: String,
    pub table: [u8; 256],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

/// One image, or nothing when all its pixels are transparent.
pub type Cell = Option<Picture>;

pub struct Sheet {
    pub name: String,
    /// Width and height of all the images, unless each one has its own.
    pub size: Option<(usize, usize)>,
    pub cells: Vec<Cell>,
    /// A PNG from which `image` lines cut their part.
    whole: Option<Picture>,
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

pub enum Tile {
    Empty,
    Number(usize),
    /// An `image` line of the sheet.
    Named(String),
}

/// Textures that can be loaded at the same time.
pub const MAX_TEXTURES: usize = 15;

/// What covers the cubes of a color in a landscape.
pub struct Texture {
    /// The color, given by its name in a palette.
    pub name: String,
    /// First of its 8 colors.
    pub color: u8,
    /// Names of the images of the top and of the sides.
    pub top: String,
    pub side: String,
    /// Where it is described, for the messages.
    pub place: String,
}

/// The image of each character of the maps made with a sheet.
pub struct Tiles {
    pub sheet: String,
    pub legend: Vec<(char, Tile)>,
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

/// Text of all the sprite files of a game together, without the files that they name.
pub const MAX_SPRITE_TEXT: usize = 1024 * 1024;
/// What one sprite file may open and cut: the files that it names, then the images of its `image` lines and the cubes of its models.
pub const MAX_OPENED: usize = 16 * 1024 * 1024;
/// Images of the sheets, empty ones included, frames of the animations, characters of the fonts and of the maps, for all the files loaded
/// together. A line counts for 16.
pub const MAX_DESCRIBED: usize = 512 * 1024;
const LINE: usize = 16;

/// The files of a cartridge, while a sprite file is read. A few lines may ask for much more than they weigh: what they make is counted
/// before it takes any memory.
struct Source<'a> {
    files: &'a Files,
    opened: std::cell::Cell<usize>,
    described: std::cell::Cell<usize>,
}

impl<'a> Source<'a> {
    fn new(files: &'a Files) -> Self {
        Self { files, opened: Default::default(), described: Default::default() }
    }

    fn read(&self, path: &str) -> Result<&'a [u8], String> {
        let bytes = self.files.get(path).ok_or_else(|| format!("the file \"{path}\" is missing: paths start from the folder of the game"))?;
        self.open(bytes.len())?;
        Ok(bytes)
    }

    fn open(&self, bytes: usize) -> Result<(), String> {
        let total = self.opened.get().saturating_add(bytes);
        self.opened.set(total);
        if total > MAX_OPENED {
            return Err(format!("this sprite file opens more than {} MB of pictures and models: share them between several files, whose names end with sprites.txt", MAX_OPENED >> 20));
        }
        Ok(())
    }

    fn describe(&self, count: usize) -> Result<(), String> {
        let total = self.described.get().saturating_add(count);
        self.described.set(total);
        if total > MAX_DESCRIBED { Err(too_many(total)) } else { Ok(()) }
    }
}

pub fn too_many(described: usize) -> String {
    format!("too much is described: {described}, the limit is {MAX_DESCRIBED}. Each image of a sheet, frame of an animation and character of a map counts for one, and each line for {LINE}")
}

/// Colors of a material, from dark to light.
const SHADES: u8 = 8;
/// Longest side of a model, in cubes.
const MAX_MODEL_SIDE: usize = 128;
/// Cubes of a model, empty ones included.
pub const MAX_CUBES: usize = 65536;

/// What the letters of a model are made of.
pub struct Materials {
    pub name: String,
    /// First of the 8 colors of each letter, by the number of its color in a drawing. 0 for the other letters.
    pub table: [u8; 36],
    /// Where it is described, for the messages.
    pub place: String,
}

/// An object made of cubes.
pub struct Model {
    pub name: String,
    /// The materials may be in another file.
    pub materials: String,
    /// Cubes to the right, to the front and up.
    pub size: [usize; 3],
    /// One letter each, as in a drawing: layers from the top, rows from the front, then from left to right.
    pub cubes: Vec<u8>,
    pub file: String,
    pub place: String,
}

#[derive(Default)]
pub struct Pictures {
    pub palettes: Vec<Palette>,
    pub named_colors: Vec<NamedColor>,
    pub colors: Vec<ColorList>,
    pub sheets: Vec<Sheet>,
    pub animations: Vec<Animation>,
    pub fonts: Vec<Font>,
    pub tiles: Vec<Tiles>,
    pub maps: Vec<Map>,
    pub materials: Vec<Materials>,
    pub models: Vec<Model>,
    pub textures: Vec<Texture>,
    /// How many things are described, as `MAX_DESCRIBED` counts them.
    pub described: usize,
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
        names.extend(self.materials.iter().map(|m| ("materials", m.name.as_str())));
        names.extend(self.models.iter().map(|m| ("model", m.name.as_str())));
        names.extend(self.textures.iter().map(|t| ("texture", t.name.as_str())));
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

/// How much light each of the 8 shades of a color gets, in percent: from dark to light.
fn shades(rgb: u32) -> [u32; 8] {
    std::array::from_fn(|shade| {
        let light = 55 + shade as u32 * 9;
        let channel = |shift: u32| (((rgb >> shift) & 255) * light / 100).min(255) << shift;
        channel(16) | channel(8) | channel(0)
    })
}

/// `1a1c2c`, or `shades(1a1c2c)` for 8 entries in a row.
fn palette_colors(value: &str) -> Result<Vec<u32>, String> {
    match value.strip_prefix("shades(").and_then(|v| v.strip_suffix(')')) {
        Some(color) => rgb(color).map(|color| shades(color).to_vec()),
        None => rgb(value).map(|color| vec![color]),
    }
}

/// The number of a palette entry, or the name of its color.
fn entry(key: &str, value: &str, names: &ColorNames) -> Result<u8, String> {
    if let Some(entry) = names.get(value) {
        return Ok(*entry);
    }
    if value.bytes().all(|b| b.is_ascii_digit()) {
        return number(key, value, 0, 255).map(|v| v as u8);
    }
    let mut known: Vec<&str> = names.keys().map(String::as_str).collect();
    known.sort_unstable();
    let known = if known.is_empty() { "none, write one in a palette such as navy=65:16203a".into() } else { known.join(", ") };
    Err(format!("{key} is a number from 0 to 255 or the name of a color, got \"{value}\". Known names: {known}"))
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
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
fn frames(source: &Source, value: &str, count: usize, sheet: &str) -> Result<Vec<usize>, String> {
    if count == 0 {
        return Err(format!("sheet \"{sheet}\" has no image yet: give them names first, such as image {sheet}.one at=0,0 size=16x16"));
    }
    let mut found = Vec::new();
    for part in value.split(',') {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        let (Ok(first), Ok(last)) = (first.parse::<usize>(), last.parse::<usize>()) else {
            return Err(format!("frames must look like 0-3 or 0,1,2,1, got \"{value}\""));
        };
        if first.max(last) >= count {
            return Err(format!("frame {} does not exist: sheet \"{sheet}\" has {count} images, from 0 to {}", first.max(last), count - 1));
        }
        source.describe(first.abs_diff(last) + 1)?;
        if first <= last { found.extend(first..=last) } else { found.extend((last..=first).rev()) }
    }
    Ok(found)
}

/// Text of a file, without the byte order mark of some editors.
fn text<'a>(source: &Source<'a>, path: &str) -> Result<std::borrow::Cow<'a, str>, String> {
    let bytes = source.read(path)?;
    Ok(String::from_utf8_lossy(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)))
}

fn cell(width: usize, height: usize, pixels: Vec<u8>) -> Cell {
    pixels.iter().any(|p| *p != 0).then_some(Picture { width, height, pixels })
}

/// One row of a drawing in a text file.
fn pixels(line: &str) -> Result<Vec<u8>, String> {
    let pixel = |letter: char| match letter {
        '.' => Ok(0),
        '0'..='9' | 'a'..='z' => Ok(letter.to_digit(36).unwrap_or(0) as u8),
        _ => Err(format!("\"{letter}\" is not a pixel: use . for transparent, 0-9 and a-z for colors 0 to 35")),
    };
    line.chars().filter(|c| !c.is_whitespace()).map(pixel).collect()
}

/// Drawings of any size, separated by an empty line or a comment.
fn drawings(source: &Source, path: &str) -> Result<Vec<Cell>, String> {
    let content = text(source, path)?;
    let mut cells = Vec::new();
    let mut rows: Vec<Vec<u8>> = Vec::new();
    // An empty line at the end closes the last drawing.
    for (index, line) in content.lines().chain([""]).enumerate() {
        let error = |message: String| format!("{path}:{}: {message}", index + 1);
        let line = line.trim();
        if !line.is_empty() && !line.starts_with('#') {
            let row = pixels(line).map_err(error)?;
            if let Some(first) = rows.first().filter(|first| first.len() != row.len()) {
                return Err(error(format!("this row has {} pixels, the rows above have {}. An empty line separates two drawings", row.len(), first.len())));
            }
            if row.len() > 256 || rows.len() == 256 {
                return Err(error("a drawing has at most 256x256 pixels".into()));
            }
            rows.push(row);
        } else if !rows.is_empty() {
            source.describe(1)?;
            cells.push(cell(rows[0].len(), rows.len(), rows.concat()));
            rows.clear();
        }
    }
    if cells.is_empty() { Err(format!("{path}: there is no image in this file")) } else { Ok(cells) }
}

/// Cuts a picture file into images, from left to right, then from top to bottom.
fn cut(source: &Source, path: &str, (width, height): (usize, usize)) -> Result<Vec<Cell>, String> {
    if path.ends_with(".png") {
        return cut_png(source, path, (width, height));
    }
    let content = text(source, path)?;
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
        let row = pixels(line).map_err(error)?;
        if row.len() % width != 0 {
            return Err(error(format!("this row has {} pixels, expected {width} for one image, or a multiple of it for images side by side", row.len())));
        }
        if let Some(first) = rows.first().filter(|first| first.len() != row.len()) {
            return Err(error(format!("this row has {} pixels, the rows above have {}", row.len(), first.len())));
        }
        rows.push(row);
        if rows.len() == height {
            source.describe(rows[0].len() / width)?;
            for left in (0..rows[0].len()).step_by(width) {
                cells.push(cell(width, height, rows.iter().flat_map(|r| &r[left..left + width]).copied().collect()));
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

/// A PNG that the build tool converted.
fn read_png(source: &Source, path: &str) -> Result<Picture, String> {
    let bytes = source.read(path)?;
    let read = || {
        let rest = bytes.strip_prefix(IMAGE_MAGIC)?;
        let side = |at: usize| Some(usize::from(u16::from_le_bytes(rest.get(at..at + 2)?.try_into().ok()?)));
        let (width, height) = (side(0)?, side(2)?);
        let pixels = rest[4..].to_vec();
        (pixels.len() == width * height).then_some(Picture { width, height, pixels })
    };
    read().ok_or_else(|| format!("{path}: this PNG was not converted, build the game with the console command"))
}

/// A part of a picture, which must be inside.
fn part_of(picture: &Picture, (left, top): (usize, usize), (width, height): (usize, usize)) -> Cell {
    cell(width, height, (top..top + height).flat_map(|y| &picture.pixels[y * picture.width + left..][..width]).copied().collect())
}

fn cut_png(source: &Source, path: &str, (width, height): (usize, usize)) -> Result<Vec<Cell>, String> {
    let picture = read_png(source, path)?;
    let (w, h) = (picture.width, picture.height);
    if w % width != 0 || h % height != 0 || w == 0 || h == 0 {
        return Err(format!("{path}: a picture of {w}x{h} cannot be cut into images of {width}x{height}"));
    }
    source.describe((w / width) * (h / height))?;
    let tops = (0..h).step_by(height);
    Ok(tops.flat_map(|top| (0..w).step_by(width).map(move |left| (left, top))).map(|at| part_of(&picture, at, (width, height))).collect())
}

fn read_map(source: &Source, path: &str) -> Result<(usize, usize, Vec<char>), String> {
    let content = text(source, path)?;
    let mut letters = Vec::new();
    let mut columns = 0;
    let mut rows = 0;
    for line in content.trim_end().lines() {
        rows += 1;
        let line = line.trim_end_matches('\r');
        let count = line.chars().count();
        if rows == 1 {
            columns = count;
        }
        if count != columns {
            return Err(format!("{path}:{rows}: this row has {count} tiles, the first one has {columns}"));
        }
        // A map that is too large is refused below, with its size.
        if columns <= 256 && rows <= 256 {
            source.describe(count)?;
            letters.extend(line.chars());
        }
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
    let all: usize = sprite_files(files).iter().map(|file| files[*file].len()).sum();
    if all > MAX_SPRITE_TEXT {
        return Err(format!("{path}: the sprite files of this game have {} KB of text together, the limit is {} KB", all.div_ceil(1024), MAX_SPRITE_TEXT / 1024));
    }
    let source = Source::new(files);
    let content = String::from_utf8_lossy(content.strip_prefix(b"\xef\xbb\xbf").unwrap_or(content));
    let mut names = color_names(files);
    let mut pictures = Pictures::default();
    let (mut images, mut others) = (Vec::new(), Vec::new());
    for (index, line) in content.lines().enumerate() {
        let place = format!("{path}:{}", index + 1);
        let found = words(line).map_err(|e| format!("{place}: {e}"))?;
        if !found.is_empty() {
            source.describe(LINE).map_err(|e| format!("{place}: {e}"))?;
        }
        match found.first().map(|w| w.key.as_str()) {
            None => {}
            // Other lines need the sheets, which may come after them.
            Some("sheet") => read_placed_line(&mut pictures, found, &source, &mut names, &place)?,
            // The images of a PNG come before the animations that count them.
            Some("image") => images.push((place, found)),
            Some(_) => others.push((place, found)),
        }
    }
    for (place, found) in images.into_iter().chain(others) {
        read_placed_line(&mut pictures, found, &source, &mut names, &place)?;
    }
    if let Some(sheet) = pictures.sheets.iter().find(|s| s.cells.is_empty()) {
        return Err(format!("{path}: sheet \"{0}\" has no size= and no image: add size=, or lines such as image {0}.heart at=0,0 size=7x6", sheet.name));
    }
    // Their images are cut: they would take memory for nothing.
    pictures.sheets.iter_mut().for_each(|sheet| sheet.whole = None);
    pictures.described = source.described.get();
    Ok(pictures)
}

/// The files that a line names have their own place in the messages.
fn read_placed_line(pictures: &mut Pictures, line: Vec<Word>, source: &Source, names: &mut ColorNames, place: &str) -> Result<(), String> {
    read_line(pictures, line, source, names, place).map_err(|message| if has_line(&message) { message } else { format!("{place}: {message}") })
}

fn read_line(pictures: &mut Pictures, mut line: Vec<Word>, source: &Source, names: &mut ColorNames, place: &str) -> Result<(), String> {
    let kind = line.remove(0).key;
    if !["palette", "colors", "sheet", "anim", "image", "font", "tiles", "map", "materials", "model", "texture"].contains(&kind.as_str()) {
        return Err(format!("\"{kind}\" is not understood: a line starts with palette, colors, sheet, anim, image, font, tiles, map, materials, model or texture"));
    }
    let in_sheet = kind == "anim" || kind == "image";
    let valid = |name: &str| if in_sheet { name.split_once('.').is_some_and(|(sheet, own)| is_name(sheet) && is_name(own)) } else { is_name(name) };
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
            let tint = settings.take("tint")?.map(|v| rgb(&v)).transpose()?;
            let position = pictures.palettes.iter().position(|p| p.name == name).unwrap_or_else(|| {
                pictures.palettes.push(Palette { name: name.clone(), from: None, tint: None, entries: vec![] });
                pictures.palettes.len() - 1
            });
            let palette = &mut pictures.palettes[position];
            palette.from = from.or(palette.from.take());
            palette.tint = tint.or(palette.tint);
            if palette.tint.is_some() && palette.from.is_none() {
                return Err("tint= changes the colors of another palette: add from=, such as from=day".into());
            }
            if settings.0.is_empty() && palette.entries.is_empty() && palette.from.is_none() {
                return Err("a palette needs colors such as 1a1c2c f4f4f4, without #".into());
            }
            let mut next = palette.entries.iter().map(|(entry, _)| usize::from(*entry) + 1).max().unwrap_or(0);
            for Word { key, value } in settings.0 {
                let (first, colors) = match value {
                    None => (next, palette_colors(&key)?),
                    Some(value) if key.bytes().all(|b| b.is_ascii_digit()) => (number("the entry", &key, 0, 255)?, palette_colors(&value)?),
                    Some(value) => {
                        if !is_name(&key) {
                            return Err(format!("\"{key}\" is not the name of a color: use letters, digits, - or _"));
                        }
                        let (wanted, color) = match value.split_once(':') {
                            Some((entry, color)) => (Some(number("the entry", entry, 0, 255)?), color),
                            None => (None, value.as_str()),
                        };
                        let known = names.get(&key).map(|entry| usize::from(*entry));
                        if let (Some(wanted), Some(known)) = (wanted, known)
                            && wanted != known
                        {
                            return Err(format!("\"{key}\" is entry {known} in another place, not {wanted}: a name is the same entry in every palette"));
                        }
                        if wanted.or(known).is_none() && palette.from.is_some() {
                            return Err(format!("\"{key}\" is a new color in a palette that comes from another: give its entry, such as {key}=66:{color}"));
                        }
                        let first = wanted.or(known).unwrap_or(next);
                        if let Ok(entry) = u8::try_from(first) {
                            names.insert(key.clone(), entry);
                            if !pictures.named_colors.iter().any(|c| c.name == key) {
                                pictures.named_colors.push(NamedColor { name: key, entry });
                            }
                        }
                        (first, palette_colors(color)?)
                    }
                };
                next = first + colors.len();
                if next > 256 {
                    return Err("a palette has at most 256 colors".into());
                }
                palette.entries.extend(colors.into_iter().enumerate().map(|(i, color)| ((first + i) as u8, color)));
            }
        }
        "colors" => {
            let mut table: [u8; 256] = std::array::from_fn(|i| i as u8);
            if let Some(all) = settings.take("all")? {
                table = [entry("all", &all, names)?; 256];
            }
            for (pixel, Word { key, value }) in settings.0.into_iter().enumerate() {
                let (pixel, color) = match value {
                    Some(value) => (number("the pixel", &key, 1, 255)?, value),
                    None => (pixel, key),
                };
                let color = entry("a color", &color, names)?;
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
            let size = settings.take("size")?.map(|v| size(&v)).transpose()?;
            settings.end("file= and size=")?;
            let (cells, whole) = match size {
                Some(size) => (cut(source, &file, size)?, None),
                None if file.ends_with(".png") => (vec![], Some(read_png(source, &file)?)),
                None => (drawings(source, &file)?, None),
            };
            pictures.sheets.push(Sheet { name, size, cells, whole });
        }
        "anim" => {
            let (sheet, Sheet { name: sheet_name, cells, .. }) = own_sheet(pictures, &name)?;
            let frames = frames(source, &settings.need("frames", "0-3")?, cells.len(), sheet_name)?;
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
            let (sheet, Sheet { name: sheet_name, cells, whole, .. }) = own_sheet(pictures, &name)?;
            let frames = if let Some(picture) = whole {
                let at = settings.need("at", "0,0")?;
                let (width, height) = size(&settings.need("size", "7x6")?)?;
                settings.end("at= and size=, because its sheet has no size=")?;
                let corner = at.split_once(',').and_then(|(x, y)| Some((x.parse::<usize>().ok()?, y.parse::<usize>().ok()?)));
                let (left, top) = corner.ok_or_else(|| format!("at must be the left column and the top row, such as 8,0, got \"{at}\""))?;
                if left.saturating_add(width) > picture.width || top.saturating_add(height) > picture.height {
                    return Err(format!("{width}x{height} pixels at {at} go out of the picture, which is {}x{}", picture.width, picture.height));
                }
                source.open(width * height)?;
                source.describe(1)?;
                let cut = part_of(picture, (left, top), (width, height));
                pictures.sheets[sheet].cells.push(cut);
                vec![pictures.sheets[sheet].cells.len() - 1]
            } else {
                if settings.take("at")?.is_some() {
                    return Err("at= is for a PNG whose sheet has no size=. In a text file, images are already apart: use frame=, from 0".into());
                }
                let frame = settings.need("frame", "4")?;
                let frames = frames(source, &frame, cells.len(), sheet_name)?;
                if frames.len() != 1 {
                    return Err(format!("an image has one frame, got \"{frame}\": use anim for several"));
                }
                settings.end("frame=")?;
                frames
            };
            pictures.animations.push(Animation { name, sheet, frames, speed: 1, looped: false });
        }
        "font" => {
            let file = settings.need("file", "assets/sheets/title.txt")?;
            let (width, height) = size(&settings.need("size", "8x8")?)?;
            let chars: Vec<char> = settings.need("chars", "\"ABC\"")?.chars().collect();
            settings.end("file=, size= and chars=")?;
            let cells = cut(source, &file, (width, height))?;
            if let Some(double) = chars.iter().enumerate().find(|(i, c)| chars[..*i].contains(c)) {
                return Err(format!("chars has \"{}\" twice", double.1));
            }
            let used = cells.iter().rposition(Option::is_some).map_or(0, |last| last + 1);
            if chars.len() > cells.len() || used > chars.len() {
                return Err(format!("chars has {} characters, but {file} has {used} images", chars.len()));
            }
            pictures.fonts.push(Font { name, width, height, glyphs: chars.into_iter().zip(cells).collect() });
        }
        "materials" => {
            let mut table = [0; 36];
            for Word { key, value } in settings.0 {
                let value = value.ok_or_else(|| format!("a material is written LETTER=COLOR, such as r=80, got \"{key}\""))?;
                let mut letters = key.chars();
                let slot = match (letters.next(), letters.next()) {
                    (Some(letter @ ('1'..='9' | 'a'..='z')), None) => letter.to_digit(36).unwrap_or(0) as usize,
                    _ => return Err(format!("a material has one character, from 1 to 9 or from a to z, got \"{key}\"")),
                };
                if table[slot] != 0 {
                    return Err(format!("material \"{key}\" is given twice"));
                }
                table[slot] = entry("the first color of a material", &value, names)?;
                if !(1..=255 - (SHADES - 1)).contains(&table[slot]) {
                    return Err(format!("material \"{key}\" uses {SHADES} colors from {value}: the first one goes from 1 to {}", 256 - usize::from(SHADES)));
                }
            }
            if table == [0; 36] {
                return Err("materials need the first of the 8 colors of each letter, such as r=80 y=88".into());
            }
            pictures.materials.push(Materials { name, table, place: place.into() });
        }
        "model" => {
            let file = settings.need("file", "assets/models/drone.txt")?;
            let size = size(&settings.need("size", "9x5")?)?;
            let materials = settings.need("materials", "ship")?;
            let depth = settings.take("depth")?.map(|v| number("depth", &v, 1, MAX_MODEL_SIDE)).transpose()?;
            let depth = match (settings.take("view")?.as_deref(), depth) {
                (None, None) => None,
                (Some("front"), Some(depth)) => Some(depth),
                (Some("front"), None) => return Err("view=front needs depth=, the number of cubes behind the drawing, such as depth=3".into()),
                (None, Some(_)) => return Err("depth= is for a model drawn with view=front: otherwise, its layers are in the file".into()),
                (Some(view), _) => return Err(format!("view must be front, or missing for layers from top to bottom, got \"{view}\"")),
            };
            settings.end("file=, size=, materials=, view=front and depth=")?;
            let (size, cubes) = read_model(source, &file, size, depth)?;
            source.open(cubes.len())?;
            pictures.models.push(Model { name, materials, size, cubes, file, place: place.into() });
        }
        "texture" => {
            let first = *names.get(&name).ok_or_else(|| format!("a texture has the name of a color, and no palette names \"{name}\": write for example palette day {name}=80:shades(5fae45)"))?;
            if !(1..=255 - (SHADES - 1)).contains(&first) {
                return Err(format!("color \"{name}\" is entry {first}: a texture needs {SHADES} colors from there, so the first one goes from 1 to {}", 256 - usize::from(SHADES)));
            }
            let top = settings.need("top", "blocks.grass")?;
            let side = settings.take("side")?.unwrap_or_else(|| top.clone());
            settings.end("top= and side=")?;
            pictures.textures.push(Texture { name, color: first, top, side, place: place.into() });
            if pictures.textures.len() > MAX_TEXTURES {
                return Err(format!("at most {MAX_TEXTURES} textures at the same time"));
            }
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
                let tile = match value.as_str() {
                    "." => Tile::Empty,
                    name if name.contains('.') => Tile::Named(value),
                    _ => Tile::Number(number("a tile", &value, 0, 65535).map_err(|e| format!("{e}. The name of an image works too, such as world.stone"))?),
                };
                legend.push((letter, tile));
            }
        }
        _ => {
            let file = settings.need("file", "assets/maps/level1.txt")?;
            let sheet = settings.need("sheet", "world")?;
            settings.end("file= and sheet=. The images of its characters are on a line of their own, such as tiles world \"#\"=3")?;
            let (columns, rows, letters) = read_map(source, &file)?;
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
        "materials" => "materials",
        "model" => "model",
        "texture" => "texture",
        _ => "palette",
    }
}

/// Entries of a palette, with those of the palette it comes from. `base` is under all of them.
/// The last value of an entry is the one that counts.
pub fn palette_entries<'a>(name: &str, find: &dyn Fn(&str) -> Option<&'a Palette>, base: &[(u8, u32)]) -> Result<Vec<(u8, u32)>, String> {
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
    let mut entries = base.to_vec();
    for palette in chain.iter().rev() {
        if let Some(tint) = palette.tint {
            entries.iter_mut().for_each(|(_, color)| *color = multiply(*color, tint));
        }
        entries.extend(&palette.entries);
    }
    Ok(entries)
}

/// Each channel of a color, multiplied by the one of a tint: ffffff changes nothing, 000000 gives black.
fn multiply(color: u32, tint: u32) -> u32 {
    let channel = |shift: u32| (((color >> shift & 255) * (tint >> shift & 255) + 127) / 255) << shift;
    channel(16) | channel(8) | channel(0)
}

/// A color between two others: `part` goes from 0 to 256.
pub fn mix(from: u32, to: u32, part: u32) -> u32 {
    let channel = |shift: u32| (((from >> shift & 255) * (256 - part) + (to >> shift & 255) * part + 128) >> 8) << shift;
    channel(16) | channel(8) | channel(0)
}

/// The sprite files of a game: `sprites.txt` first, then by name.
pub fn sprite_files(files: &Files) -> Vec<&str> {
    let mut found: Vec<&str> = files.keys().map(String::as_str).filter(|f| is_sprite_file(f)).collect();
    found.sort_by_key(|f| (*f != "sprites.txt", *f));
    found
}

/// Reads the cubes of a model: its layers from top to bottom, or one drawing of its front, `depth` cubes thick.
fn read_model(source: &Source, path: &str, (width, side): (usize, usize), depth: Option<usize>) -> Result<([usize; 3], Vec<u8>), String> {
    if path.ends_with(".png") {
        return Err(format!("{path}: a model is a text file, with a letter for each cube"));
    }
    let layers = cut(source, path, (width, side))?;
    let pixels = |layer: &Cell| layer.as_ref().map_or(vec![0; width * side], |p| p.pixels.clone());
    let (size, cubes) = match depth {
        None => ([width, side, layers.len()], layers.iter().flat_map(pixels).collect::<Vec<u8>>()),
        Some(depth) => {
            let [drawing] = &layers[..] else {
                return Err(format!("{path}: with view=front, a model has one drawing, got {}", layers.len()));
            };
            // Whoever faces the object has its right side on their left.
            let rows = pixels(drawing).chunks_exact(width).flat_map(|row| row.iter().rev().copied().collect::<Vec<u8>>().repeat(depth)).collect();
            ([width, depth, side], rows)
        }
    };
    if size.iter().any(|s| *s > MAX_MODEL_SIDE) || cubes.len() > MAX_CUBES {
        let [width, depth, height] = size;
        return Err(format!("{path}: a model of {width}x{depth}x{height} cubes is too large: {MAX_MODEL_SIDE} per side and {MAX_CUBES} in all are the limits"));
    }
    if cubes.iter().all(|c| *c == 0) {
        return Err(format!("{path}: this model has no cube"));
    }
    Ok((size, cubes))
}

/// The letter of a color number in a drawing.
fn letter(color: usize) -> char {
    char::from_digit(color as u32, 36).unwrap_or('?')
}

/// The cubes of a model, each as the first of the 8 colors of its material. 0 is an empty place.
pub fn colored_cubes(model: &Model, materials: &Materials) -> Result<Vec<u8>, String> {
    let color = |cube: &u8| match (cube, materials.table[usize::from(*cube)]) {
        (0, _) => Ok(0),
        (_, 0) => {
            let known: Vec<String> = (1..36).filter(|c| materials.table[*c] != 0).map(|c| letter(c).to_string()).collect();
            Err(format!("{}: model \"{}\" has a cube \"{}\", which is not in materials {}: {}", model.file, model.name, letter(usize::from(*cube)), materials.name, known.join(", ")))
        }
        (_, first) => Ok(first),
    };
    model.cubes.iter().map(color).collect()
}

/// Checks the two images of a texture, which `find` gives by their names.
pub fn check_texture<'a>(texture: &Texture, find: &dyn Fn(&str) -> Option<&'a Cell>) -> Result<(), String> {
    let place = &texture.place;
    let size = |name: &str| {
        let picture = find(name).ok_or_else(|| format!("{place}: no image is named \"{name}\""))?;
        let picture = picture.as_ref().ok_or_else(|| format!("{place}: the image \"{name}\" is empty"))?;
        // The sides use the colors 3 and 5 places before.
        if let Some(color) = picture.pixels.iter().find(|c| **c < 6) {
            return Err(format!("{place}: the image \"{name}\" has a pixel of color {color}: a texture has no hole, and is drawn with the lightest of the 8 colors of its materials. In a PNG, a color given to two entries is the first one"));
        }
        Ok((picture.width, picture.height))
    };
    let ((width, height), (side_width, side_height)) = (size(&texture.top)?, size(&texture.side)?);
    if ![4, 8, 16].contains(&width) || height != width {
        return Err(format!("{place}: the top of a texture is 4x4, 8x8 or 16x16, \"{}\" is {width}x{height}", texture.top));
    }
    if side_width != width || ![width, 2 * width].contains(&side_height) {
        let double = 2 * width;
        return Err(format!("{place}: with this top, the side is {width}x{width}, or {width}x{double} when the cubes below are different: \"{}\" is {side_width}x{side_height}", texture.side));
    }
    Ok(())
}

/// Number, in its sheet, of the image that a line names.
pub fn named_image<'a>(mut animations: impl Iterator<Item = &'a Animation>, name: &str) -> Option<usize> {
    animations.find(|a| a.name == name).map(|a| a.frames[0])
}

/// The image of each character of the maps, or nothing for an empty cell. `named` finds the images that have a name.
fn legend(tiles: &Tiles, sheet: &Sheet, named: &dyn Fn(&str) -> Option<usize>) -> Result<Vec<(char, Option<usize>)>, String> {
    let count = sheet.cells.len();
    let number = |tile: &Tile| match tile {
        Tile::Empty => Ok(None),
        Tile::Number(tile) if *tile < count => Ok(Some(*tile)),
        Tile::Number(tile) => Err(format!("{}: tile {tile} does not exist: sheet \"{}\" has {count} images, from 0 to {}", tiles.place, sheet.name, count - 1)),
        Tile::Named(name) if name.split('.').next() != Some(&sheet.name) => Err(format!("{}: \"{name}\" is not in sheet \"{}\"", tiles.place, sheet.name)),
        Tile::Named(name) => named(name).map(Some).ok_or_else(|| format!("{}: no image is named \"{name}\"", tiles.place)),
    };
    tiles.legend.iter().map(|(letter, tile)| Ok((*letter, number(tile)?))).collect()
}

/// The image of each cell of a map in its sheet, or nothing when the cell is empty. Checks everything on the way.
pub fn map_images(map: &Map, sheet: &Sheet, tiles: Option<&Tiles>, named: &dyn Fn(&str) -> Option<usize>) -> Result<Vec<Option<usize>>, String> {
    let (place, name) = (&map.place, &sheet.name);
    if ![Some((8, 8)), Some((16, 16))].contains(&sheet.size) {
        let size = sheet.size.map_or("different sizes".into(), |(w, h)| format!("{w}x{h}"));
        return Err(format!("{place}: the tiles of a map are 8x8 or 16x16, sheet \"{name}\" has images of {size}"));
    }
    let tiles = tiles.ok_or_else(|| format!("{place}: a line must give the images of the characters, such as tiles {name} \"#\"=3 \"o\"=7"))?;
    let legend = legend(tiles, sheet, named)?;
    let image = |(position, letter): (usize, &char)| match legend.iter().find(|(known, _)| known == letter) {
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
            palette_entries(&palette.name, &|name| palettes().find(|p| p.name == name), &[]).map_err(|e| format!("{file}: {e}"))?;
        }
        let named = |name: &str| named_image(parsed.iter().flat_map(|(_, p)| &p.animations), name);
        for map in &pictures.maps {
            let sheet = parsed.iter().flat_map(|(_, p)| &p.sheets).find(|s| s.name == map.sheet);
            let sheet = sheet.ok_or_else(|| format!("{}: no sheet is named \"{}\"", map.place, map.sheet))?;
            map_images(map, sheet, parsed.iter().flat_map(|(_, p)| &p.tiles).find(|t| t.sheet == map.sheet), &named)?;
        }
        for model in &pictures.models {
            let materials = parsed.iter().flat_map(|(_, p)| &p.materials).find(|m| m.name == model.materials);
            colored_cubes(model, materials.ok_or_else(|| format!("{}: no materials are named \"{}\"", model.place, model.materials))?)?;
        }
        let cell = |name: &str| {
            let (_, pictures) = parsed.iter().find(|(_, p)| p.animations.iter().any(|a| a.name == name))?;
            let animation = pictures.animations.iter().find(|a| a.name == name)?;
            Some(&pictures.sheets[animation.sheet].cells[animation.frames[0]])
        };
        for texture in &pictures.textures {
            check_texture(texture, &cell)?;
        }
        for tiles in &pictures.tiles {
            let sheet = parsed.iter().flat_map(|(_, p)| &p.sheets).find(|s| s.name == tiles.sheet);
            legend(tiles, sheet.ok_or_else(|| format!("{}: no sheet is named \"{}\"", tiles.place, tiles.sheet))?, &named)?;
        }
    }
    Ok(())
}

/// Files named by the `file=` settings of a sprite file, wrong lines aside.
pub fn named_files(content: &str) -> Vec<String> {
    let lines = content.lines().filter_map(|line| words(line).ok());
    lines.flatten().filter(|w| w.key == "file").filter_map(|w| w.value).collect()
}

/// Reads the palettes of a sprite file, without any other file. Wrong lines are for `check_game`.
fn read_palettes(content: &str, names: &mut ColorNames) -> Vec<Palette> {
    let mut pictures = Pictures::default();
    for line in content.lines().filter_map(|line| words(line).ok()).filter(|w| w.first().is_some_and(|w| w.key == "palette")) {
        let _ = read_line(&mut pictures, line, &Source::new(&Files::new()), names, "");
    }
    pictures.palettes
}

/// Names of the colors in all the palettes of a game. The first line that has a name decides.
fn color_names(files: &Files) -> ColorNames {
    let mut names = ColorNames::new();
    for file in sprite_files(files) {
        read_palettes(&String::from_utf8_lossy(&files[file]), &mut names);
    }
    names
}

/// Every palette of a game.
pub fn palettes(files: &Files) -> Vec<Palette> {
    let mut names = color_names(files);
    sprite_files(files).into_iter().flat_map(|file| read_palettes(&String::from_utf8_lossy(&files[file]), &mut names)).collect()
}

/// What is accepted but looks wrong: the materials that share some of their colors, or that no palette colors.
pub fn suspicious(files: &Files) -> Vec<String> {
    let parsed: Vec<Pictures> = sprite_files(files).into_iter().filter_map(|file| parse(file, files).ok()).collect();
    let palettes: Vec<&Palette> = parsed.iter().flat_map(|p| &p.palettes).collect();
    let find = |name: &str| palettes.iter().copied().find(|p| p.name == name);
    let given: Vec<Vec<(u8, u32)>> = palettes.iter().filter_map(|p| palette_entries(&p.name, &find, &[]).ok()).collect();
    let mut found = Vec::new();
    let all: Vec<(&Materials, char, u8)> =
        parsed.iter().flat_map(|p| &p.materials).flat_map(|m| (1..36).filter(|c| m.table[*c] != 0).map(move |c| (m, letter(c), m.table[c]))).collect();
    for (index, (materials, letter, first)) in all.iter().enumerate() {
        if let Some((other, other_letter, other_first)) = all[..index].iter().find(|(_, _, f)| f != first && f.abs_diff(*first) < SHADES) {
            found.push(format!(
                "{}: material \"{letter}\" of {} has the colors {first} to {}, and \"{other_letter}\" of {} starts at {other_first}: each one needs {SHADES} colors of its own",
                materials.place, materials.name, first + (SHADES - 1), other.name
            ));
        }
        let missing = (*first..first + SHADES).find(|entry| !given.iter().any(|entries| entries.iter().any(|(e, _)| e == entry)));
        if let Some(missing) = missing.filter(|_| !given.is_empty()) {
            found.push(format!(
                "{}: no palette gives color {missing}, which material \"{letter}\" of {} uses: write 8 shades, such as {first}=shades(e83c3c)",
                materials.place, materials.name
            ));
        }
    }
    found
}

/// A line of a sprite file without its comment, and without spaces around it.
fn without_comment(line: &str) -> &str {
    // `quoted` is inside quotes, `start` at the beginning of a word, `part` at the beginning of a key or of a value.
    let (mut quoted, mut start, mut part, mut skip) = (false, true, true, false);
    for (index, letter) in line.char_indices() {
        if skip {
            skip = false;
        } else if quoted {
            (quoted, skip) = (letter != '"', letter == '\\');
        } else if letter.is_whitespace() {
            (start, part) = (true, true);
        } else if letter == '#' && start {
            return line[..index].trim();
        } else {
            (quoted, start, part) = (letter == '"' && part, false, letter == '=');
        }
    }
    line.trim()
}

/// The files that describe the pictures of a game, without what only helps their author. Nothing else changes.
pub fn without_comments(files: &Files) -> Files {
    let mut found = Files::new();
    for file in sprite_files(files) {
        let content = String::from_utf8_lossy(&files[file]);
        let lines: Vec<&str> = content.trim_start_matches('\u{feff}').lines().map(without_comment).filter(|l| !l.is_empty()).collect();
        found.insert(file.into(), lines.join("\n").into_bytes());
        for line in content.lines().filter_map(|line| words(line).ok()) {
            // In a map, # is a tile.
            let is_map = line.first().is_some_and(|w| w.key == "map");
            for path in line.iter().filter(|w| w.key == "file").filter_map(|w| w.value.as_ref()) {
                let Some(bytes) = files.get(path) else { continue };
                let drawing = path.ends_with(".txt") && !is_map;
                let content = if drawing { drawing_without_comments(&String::from_utf8_lossy(bytes)).into_bytes() } else { bytes.clone() };
                found.insert(path.clone(), content);
            }
        }
    }
    found
}

/// Empty lines stay: they separate the images.
fn drawing_without_comments(content: &str) -> String {
    let lines = content.trim_start_matches('\u{feff}').lines().map(|l| if l.trim_start().starts_with('#') { "" } else { l.trim() });
    let mut kept: Vec<&str> = Vec::new();
    for line in lines {
        if !line.is_empty() || kept.last().is_some_and(|last| !last.is_empty()) {
            kept.push(line);
        }
    }
    kept.join("\n")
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
        let dot = |pixels| cell(2, 2, pixels);
        assert_eq!(pictures.sheets[0].cells, [dot(vec![1, 0, 0, 0]), dot(vec![0, 2, 0, 0]), dot(vec![0, 0, 3, 0])]);
        // Images come first: an animation may count those of a PNG.
        let animation = &pictures.animations[1];
        assert_eq!((animation.name.as_str(), &animation.frames[..], animation.speed, animation.looped), ("dots.all", &[2, 1, 0, 1][..], 30, false));
        assert_eq!((pictures.animations[0].name.as_str(), &pictures.animations[0].frames[..]), ("dots.last", &[2][..]));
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
        let night = palette_entries("night", &|name| pictures.palettes.iter().find(|p| p.name == name), &[]).unwrap();
        assert_eq!(night, [(0, 0), (1, 0x111111), (2, 0x222222), (1, 0x010101)]);
        assert_eq!(pictures.colors[0].table[..4], [0, 5, 6, 3]);
        assert_eq!((pictures.colors[0].table[9], pictures.colors[1].table[0], pictures.colors[1].table[200]), (7, 0, 2));
        assert_eq!(pictures.fonts[0].glyphs.iter().map(|g| g.0).collect::<String>(), "#\" ");
        let cells = map_images(&pictures.maps[0], &pictures.sheets[0], pictures.tiles.first(), &|_| None).unwrap();
        assert_eq!(cells, [Some(1), None, Some(0), None, None, None]);
        assert_eq!(check_game(&files), Ok(()));
        assert_eq!((pictures.maps[0].columns, pictures.maps[0].rows), (3, 2));
    }

    /// A few lines may ask for much more memory than they weigh.
    #[test]
    fn small_files_cannot_ask_for_too_much_memory() {
        let png = |width: u16, height: u16| [&IMAGE_MAGIC[..], &width.to_le_bytes(), &height.to_le_bytes(), &vec![1; usize::from(width) * usize::from(height)]].concat();
        let with = |lines: String| {
            let mut files = Files::new();
            files.insert("a.png".into(), png(1024, 1024));
            files.insert("b.txt".into(), format!("{}\n", "1".repeat(128)).repeat(128).into_bytes());
            files.insert("map.txt".into(), vec![b'#'; 256]);
            files.insert("big.txt".into(), format!("{}\n", "#".repeat(300)).repeat(300).into_bytes());
            files.insert("sprites.txt".into(), lines.into_bytes());
            files
        };
        let refusal = |lines: String| parse("sprites.txt", &with(lines)).err().unwrap();
        let many = |count: usize, line: &str| (0..count).map(|i| line.replace('@', &i.to_string()) + "\n").collect::<String>();
        let (opened, described) = ("opens more than 16 MB", "the limit is 524288");
        assert!(refusal(many(17, "sheet s@ file=a.png size=256x256")).contains(opened));
        assert!(refusal("sheet s file=a.png\n".to_owned() + &many(300, "image s.i@ at=0,0 size=256x256")).contains(opened));
        assert!(refusal(many(300, "model m@ file=b.txt size=128x128 materials=x view=front depth=4")).contains(opened));
        assert!(refusal("sheet s file=a.png size=1x1".into()).starts_with("sprites.txt:1: too much is described: 1048592, "));
        assert!(refusal("sheet s file=a.png size=8x8\n".to_owned() + &many(40, "anim s.a@ frames=0-16383")).contains(described));
        assert!(refusal(many(33_000, "palette p@ ff0000")).contains(described));
        assert!(refusal("#".repeat(MAX_SPRITE_TEXT + 1)).contains("1025 KB of text together, the limit is 1024 KB"));
        assert!(refusal("map m file=big.txt sheet=s".into()).contains("this one is 300x300"));
        assert_eq!(parse("sprites.txt", &with("map m file=map.txt sheet=s".into())).unwrap().described, 256 + LINE);
    }

    #[test]
    fn a_sheet_may_hold_images_of_any_size() {
        let mut files = files(&[
            ("sprites.txt", "anim hud.beat frames=0-1 speed=4\nsheet hud file=hud.png\nimage hud.heart at=1,0 size=2x1\nimage hud.dot at=0,1 size=1x1\n\
                sheet things file=things.txt\nimage things.big frame=1\nsheet world file=tile.txt size=8x8\nimage world.wall frame=0\n\
                tiles world \"#\"=world.wall\nmap m file=m.txt sheet=world"),
            ("things.txt", "# small\n1\n\n234\n..5\n# end\n"),
            ("tile.txt", &"11111111\n".repeat(8)),
            ("m.txt", "#."),
        ]);
        files.insert("hud.png".into(), [&IMAGE_MAGIC[..], &[3, 0, 2, 0, 1, 2, 3, 4, 5, 6]].concat());
        assert_eq!(check_game(&files), Ok(()));
        let pictures = parse("sprites.txt", &files).unwrap();
        assert_eq!(pictures.sheets[0].cells, [cell(2, 1, vec![2, 3]), cell(1, 1, vec![4])]);
        assert_eq!(pictures.sheets[1].cells, [cell(1, 1, vec![1]), cell(3, 2, vec![2, 3, 4, 0, 0, 5])]);
        assert_eq!(pictures.animations.iter().map(|a| (a.name.as_str(), a.frames.clone())).collect::<Vec<_>>(), [
            ("hud.heart", vec![0]), ("hud.dot", vec![1]), ("things.big", vec![1]), ("world.wall", vec![0]), ("hud.beat", vec![0, 1]),
        ]);
        for (line, expected) in [
            ("sheet hud file=hud.png", "sheet \"hud\" has no size= and no image"),
            ("sheet hud file=hud.png\nimage hud.a at=2,0 size=2x1", "go out of the picture, which is 3x2"),
            ("sheet hud file=hud.png\nimage hud.a frame=0", "at= is missing"),
            ("sheet hud file=hud.png\nimage hud.a at=x size=1x1", "at must be the left column"),
            ("sheet hud file=hud.png size=3x2\nimage hud.a at=0,0 size=1x1", "at= is for a PNG"),
            ("sheet a file=things.txt\nmap m file=m.txt sheet=a", "has images of different sizes"),
            ("sheet a file=tile.txt size=8x8\ntiles a \"#\"=a.no", "no image is named \"a.no\""),
            ("sheet a file=tile.txt size=8x8\ntiles a \"#\"=b.no", "\"b.no\" is not in sheet \"a\""),
        ] {
            files.insert("sprites.txt".into(), line.as_bytes().to_vec());
            let error = check_game(&files).unwrap_err();
            assert!(error.contains(expected), "{line:?} says {error:?}");
        }
    }

    #[test]
    fn colors_have_the_same_name_everywhere() {
        let files = files(&[
            ("a.sprites.txt", "colors hit 0 navy 2=gold all=7"),
            ("b.sprites.txt", "palette day 000000 sky=0000ff navy=65:16203a 111111 ramp=80:shades(ffffff) 222222\npalette night from=day tint=ff0080 navy=010203 gold=90:ffe05a"),
        ]);
        assert_eq!(check_game(&files), Ok(()));
        let table = &parse("a.sprites.txt", &files).unwrap().colors[0].table;
        assert_eq!(table[..4], [0, 65, 90, 7]);
        let day = &palettes(&files)[0].entries;
        assert_eq!((day[1], day[3], day[4], day[11], day[12]), ((1, 0x0000ff), (66, 0x111111), (80, 0x8c8c8c), (87, 0xffffff), (88, 0x222222)));
        for (line, expected) in [
            ("palette a navy=1:000000 navy=2:000000", "\"navy\" is entry 1 in another place, not 2"),
            ("palette a tint=ffffff", "tint= changes the colors of another palette"),
            ("palette a 250=shades(ffffff)", "at most 256 colors"),
            ("palette a 000000\npalette b from=a navy=000000", "give its entry, such as navy=66:000000"),
            ("palette a na.vy=000000", "is not the name of a color"),
            ("palette a navy=300:000000", "the entry must be a whole number from 0 to 255"),
            ("palette a navy=000000\ncolors b 0 gold", "a color is a number from 0 to 255 or the name of a color, got \"gold\". Known names: navy"),
        ] {
            let error = check_game(&self::files(&[("sprites.txt", line)])).unwrap_err();
            assert!(error.contains(expected), "{line:?} says {error:?}");
        }
    }

    #[test]
    fn published_files_have_no_comments() {
        let files = files(&[
            ("sprites.txt", "# secret\n\nsheet a file=a.txt size=1x1  # why\nfont f file=a.txt size=1x1 chars=\"#\\\" \" # c\n  map m file=m.txt sheet=a"),
            ("a.txt", "# one\n1\n\n\n# two\n 2 \n"),
            ("m.txt", "# .\n"),
            ("notes.txt", "x"),
        ]);
        let lean = without_comments(&files);
        let text = |name: &str| String::from_utf8(lean[name].clone()).unwrap();
        assert_eq!(text("sprites.txt"), "sheet a file=a.txt size=1x1\nfont f file=a.txt size=1x1 chars=\"#\\\" \"\nmap m file=m.txt sheet=a");
        assert_eq!((text("a.txt").as_str(), text("m.txt").as_str(), lean.contains_key("notes.txt")), ("1\n\n2", "# .\n", false));
    }

    #[test]
    fn models_are_cut_into_layers() {
        let mut files = files(&[
            ("sprites.txt", "palette day red=80:shades(ff0000) 88=shades(00ff00)\nmaterials ship r=red g=88\n\
                model drone file=drone.txt size=3x2 materials=ship\nmodel sign file=sign.txt size=3x2 materials=ship view=front depth=2"),
            ("drone.txt", "# top\n.r.\n...\n\n# middle\n...\n...\n\nggg\ng.r\n"),
            ("sign.txt", "r..\nrg."),
        ]);
        assert_eq!((check_game(&files), suspicious(&files)), (Ok(()), vec![]));
        let pictures = parse("sprites.txt", &files).unwrap();
        let cubes = |model: usize| colored_cubes(&pictures.models[model], &pictures.materials[0]).unwrap();
        assert_eq!((pictures.models[0].size, cubes(0)), ([3, 2, 3], vec![0, 80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 88, 88, 88, 88, 0, 80]));
        // Seen from above: the letters are mirrored, so that they are right for whoever faces them.
        assert_eq!((pictures.models[1].size, cubes(1)), ([3, 2, 2], vec![0, 0, 80, 0, 0, 80, 0, 88, 80, 0, 88, 80]));
        for (line, expected) in [
            ("materials a rr=8", "a material has one character"),
            ("materials a r=8 r=9", "is given twice"),
            ("materials a r=250", "goes from 1 to 248"),
            ("materials a r=0", "goes from 1 to 248"),
            ("materials a r", "LETTER=COLOR"),
            ("materials a", "materials need"),
            ("model a file=sign.txt size=3x2 materials=b", "sprites.txt:1: no materials are named \"b\""),
            ("model a file=sign.txt size=3x2 materials=b view=front", "view=front needs depth="),
            ("model a file=sign.txt size=3x2 materials=b depth=2", "depth= is for a model drawn with view=front"),
            ("model a file=sign.txt size=3x2 materials=b view=top depth=2", "view must be front"),
            ("model a file=drone.txt size=3x2 materials=b view=front depth=2", "drone.txt: with view=front, a model has one drawing, got 3"),
            ("model a file=sign.txt size=3x2 materials=b view=front depth=200", "depth must be a whole number from 1 to 128"),
            ("materials b r=80 d=8\nmodel a file=sign.txt size=3x2 materials=b", "sign.txt: model \"a\" has a cube \"g\", which is not in materials b: d, r"),
        ] {
            files.insert("sprites.txt".into(), line.as_bytes().to_vec());
            let error = check_game(&files).unwrap_err();
            assert!(error.contains(expected), "{line:?} says {error:?}");
        }
        files.insert("sprites.txt".into(), b"palette day 80=shades(ff0000)\nmaterials a r=80 g=80\nmaterials b x=84".to_vec());
        let told = suspicious(&files);
        assert!(told.len() == 2 && told[0].starts_with("sprites.txt:3: material \"x\" of b has the colors 84 to 91") && told[1].contains("no palette gives color 88"), "{told:?}");
    }

    #[test]
    fn textures_cover_a_named_color() {
        let mut files = files(&[("sprites.txt", ""), ("blocks.txt", ""), ("small.txt", "7777\n7777\n7777\n7777\n\n....\n7777\n7777\n7777\n\n66\n66\n\n1111\n1111\n1111\n1111")]);
        let block = ["oooooooo"; 8].join("\n");
        let tall = [block.as_str(); 2].join("\n");
        files.insert("blocks.txt".into(), format!("{block}\n\n{tall}\n").into_bytes());
        let game = |line: &str| {
            let text = format!("{line}\npalette day grass=17:shades(5fae45) low=0:000000\nsheet blocks file=blocks.txt\nimage blocks.top frame=0\nimage blocks.side frame=1\n\
                sheet small file=small.txt\nimage small.full frame=0\nimage small.hole frame=1\nimage small.tiny frame=2\nimage small.dark frame=3");
            [("sprites.txt".to_owned(), text.into_bytes())]
        };
        for line in ["texture grass top=blocks.top side=blocks.side", "texture grass top=blocks.top", "texture grass top=small.full"] {
            files.extend(game(line));
            assert_eq!(check_game(&files), Ok(()), "{line}");
        }
        for (line, expected) in [
            ("texture gras top=blocks.top", "no palette names \"gras\""),
            ("texture low top=blocks.top", "the first one goes from 1 to 248"),
            ("texture grass", "top="),
            ("texture grass top=blocks.top file=a", "top= and side="),
            ("texture grass top=blocks.nothing", "sprites.txt:1: no image is named \"blocks.nothing\""),
            ("texture grass top=small.tiny", "4x4, 8x8 or 16x16, \"small.tiny\" is 2x2"),
            ("texture grass top=blocks.side", "\"blocks.side\" is 8x16"),
            ("texture grass top=blocks.top side=small.full", "the side is 8x8, or 8x16"),
            ("texture grass top=small.hole", "a pixel of color 0"),
            ("texture grass top=small.dark", "a pixel of color 1"),
            ("texture grass top=blocks.top\ntexture grass top=blocks.top", "texture \"grass\""),
        ] {
            files.extend(game(line));
            let error = check_game(&files).unwrap_err();
            assert!(error.contains(expected), "{line:?} says {error:?}");
        }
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
