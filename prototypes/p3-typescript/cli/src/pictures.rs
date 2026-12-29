//! Checks the sprite files of a game, and turns its PNG files into color numbers.

use console_core::sprites_text::{self, Files, IMAGE_MAGIC, PNG_COLORS};
use std::{collections::{BTreeMap, BTreeSet}, fs, io::Cursor, path::Path};

/// What the pictures of a game add to its cartridge.
#[derive(Default)]
pub struct Pictures {
    /// Text files that describe pictures, already checked.
    pub texts: Vec<(String, Vec<u8>)>,
    /// PNG files as color numbers, and the colors that they add to the palettes.
    pub converted: Vec<(String, Vec<u8>)>,
    pub warnings: Vec<String>,
    /// Everything that the console reads by itself.
    files: Files,
}

/// `texts` and `images` are the paths of the `.txt` and `.png` files, from the folder of the game.
pub fn read(root: &Path, texts: &[String], images: &[String]) -> Result<Pictures, String> {
    let read = |file: &String| fs::read(root.join(file)).map_err(|e| format!("{file}: {e}"));
    let mut files = Files::new();
    for file in texts {
        files.insert(file.clone(), read(file)?);
    }
    let sprite_files: Vec<String> = sprites_text::sprite_files(&files).into_iter().map(str::to_owned).collect();
    let content = |file: &String| String::from_utf8_lossy(&files[file]).into_owned();
    let named: BTreeSet<String> = sprite_files.iter().flat_map(|f| sprites_text::named_files(&content(f))).collect();
    let mut found = Pictures::default();
    for image in images.iter().filter(|i| !named.contains(*i)) {
        found.warnings.push(format!("{image} is not in the game: no line of a sprites.txt file names it"));
    }

    let palettes = sprites_text::palettes(&files);
    let mut palette = Colors::default();
    for each in &palettes {
        // A wrong palette is reported with its line by the check below.
        let entries = sprites_text::palette_entries(&each.name, &|name| palettes.iter().find(|p| p.name == name), &[]);
        palette.declare(&entries.unwrap_or_default());
    }
    for image in images.iter().filter(|i| named.contains(*i)) {
        let picture = decode(&read(image)?).map_err(|e| format!("{image}: {e}"))?;
        if picture.half_transparent {
            found.warnings.push(format!("{image} has half transparent pixels: they become opaque from 50%, and invisible below"));
        }
        let converted = palette.convert(image, &picture);
        files.insert(image.clone(), converted.clone());
        found.converted.push((image.clone(), converted));
    }
    let added = palette.finish()?;
    if !added.is_empty() {
        files.insert(PNG_COLORS.into(), added.clone());
        found.converted.push((PNG_COLORS.into(), added));
    }
    sprites_text::check_game(&files)?;
    found.warnings.extend(sprites_text::suspicious(&files));
    let wanted = sprite_files.iter().chain(named.iter().filter(|n| n.ends_with(".txt") && !sprites_text::is_sprite_file(n)));
    found.texts = wanted.map(|file| (file.clone(), files[file].clone())).collect();
    found.files = files;
    Ok(found)
}

impl Pictures {
    /// An image as a PNG, with the colors of the first palette. `name` is `SHEET`, `SHEET:NUMBER` or `SHEET.NAME`.
    pub fn icon(&self, name: &str) -> Result<Vec<u8>, String> {
        let parsed = sprites_text::sprite_files(&self.files).into_iter().map(|f| sprites_text::parse(f, &self.files)).collect::<Result<Vec<_>, _>>()?;
        let named = parsed.iter().flat_map(|p| &p.animations).find(|a| a.name == name).map(|a| a.frames[0].to_string());
        let (sheet, number) = match &named {
            Some(frame) => (name.split('.').next().unwrap_or(name), frame.as_str()),
            None => name.split_once(':').unwrap_or((name, "0")),
        };
        let found = parsed.iter().flat_map(|p| &p.sheets).find(|s| s.name == sheet).ok_or_else(|| format!("icon: no sheet is named \"{sheet}\""))?;
        let picture = number.parse().ok().and_then(|n: usize| found.cells.get(n)).and_then(Option::as_ref);
        let picture = picture.ok_or_else(|| format!("icon: sheet \"{sheet}\" has no image {number}"))?;
        let palettes: Vec<_> = parsed.iter().flat_map(|p| &p.palettes).collect();
        let added = console_core::png_colors(&self.files);
        let entries = match palettes.first() {
            Some(first) => sprites_text::palette_entries(&first.name, &|name| palettes.iter().copied().find(|p| p.name == name), &added)?,
            None => added,
        };
        let mut palette = console_core::default_palette();
        for (entry, color) in entries {
            palette[usize::from(entry)] = color;
        }
        let pixels: Vec<Option<u32>> = picture.pixels.iter().map(|p| (*p != 0).then(|| palette[usize::from(*p)])).collect();
        encode(picture.width as u32, picture.height as u32, &pixels)
    }
}

/// The smallest PNG of these pixels: with a table of colors when there are few of them.
fn encode(width: u32, height: u32, pixels: &[Option<u32>]) -> Result<Vec<u8>, String> {
    // The transparent color comes first: the table of transparency then has one value.
    let colors: BTreeSet<Option<u32>> = pixels.iter().copied().collect();
    let transparent = colors.contains(&None);
    let rgb = |color: &Option<u32>| color.unwrap_or(0).to_be_bytes();
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_compression(png::Compression::High);
    let data: Vec<u8> = if colors.len() <= 256 {
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_filter(png::Filter::NoFilter);
        encoder.set_palette(colors.iter().flat_map(|c| rgb(c)[1..].to_vec()).collect::<Vec<u8>>());
        if transparent {
            encoder.set_trns(&[0u8][..]);
        }
        let entries: BTreeMap<_, u8> = colors.iter().zip(0..=255).collect();
        pixels.iter().map(|p| entries[p]).collect()
    } else if transparent {
        encoder.set_color(png::ColorType::Rgba);
        pixels.iter().flat_map(|p| p.map_or(0, |color| color << 8 | 255).to_be_bytes()).collect()
    } else {
        encoder.set_color(png::ColorType::Rgb);
        pixels.iter().flat_map(|p| rgb(p)[1..].to_vec()).collect()
    };
    encoder.write_header().and_then(|mut w| w.write_image_data(&data)).map_err(|e| e.to_string())?;
    Ok(out)
}

/// A PNG file named by `cart.txt`. It is written again, without what a drawing program may tell about its author.
pub fn file(root: &Path, key: &str, name: &str, size: Option<(u32, u32)>) -> Result<Vec<u8>, String> {
    let error = |message: String| format!("{key}={name}: {message}");
    let picture = fs::read(root.join(name)).map_err(|e| error(e.to_string())).and_then(|f| decode(&f).map_err(error))?;
    if let Some((width, height)) = size.filter(|size| *size != (picture.width, picture.height)) {
        return Err(error(format!("the picture is {}x{}, expected {width}x{height}", picture.width, picture.height)));
    }
    if size.is_none() && picture.width.max(picture.height) > 256 {
        return Err(error(format!("the picture is {}x{}, at most 256x256", picture.width, picture.height)));
    }
    encode(picture.width, picture.height, &picture.pixels)
}

struct Picture {
    width: u32,
    height: u32,
    /// RGB, or nothing for a transparent pixel.
    pixels: Vec<Option<u32>>,
    half_transparent: bool,
}

fn decode(file: &[u8]) -> Result<Picture, String> {
    let mut decoder = png::Decoder::new(Cursor::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width > 4096 || height > 4096 {
        return Err(format!("{width}x{height} pixels, the limit is 4096x4096"));
    }
    let mut bytes = vec![0; reader.output_buffer_size().ok_or("this picture is too large")?];
    let info = reader.next_frame(&mut bytes).map_err(|e| e.to_string())?;
    let samples = info.color_type.samples();
    let mut half_transparent = false;
    let pixels = bytes[..info.buffer_size()]
        .chunks_exact(samples)
        .map(|p| {
            let (r, g, b) = if samples < 3 { (p[0], p[0], p[0]) } else { (p[0], p[1], p[2]) };
            let alpha = if samples % 2 == 0 { p[samples - 1] } else { 255 };
            half_transparent |= !matches!(alpha, 0 | 255);
            (alpha >= 128).then(|| u32::from_be_bytes([0, r, g, b]))
        })
        .collect();
    Ok(Picture { width, height, pixels, half_transparent })
}

/// Entries of the palettes of a game, all of them together.
#[derive(Default)]
struct Colors {
    /// Entry of each color. The first palette that has it wins.
    known: BTreeMap<u32, u8>,
    declared: BTreeSet<u8>,
    /// Colors that only the PNG files have, in the order they are found.
    added: Vec<u32>,
    /// How many of them each file brought.
    users: Vec<(String, usize)>,
}

impl Colors {
    fn declare(&mut self, entries: &[(u8, u32)]) {
        // The last value of an entry is the one that is shown.
        for (entry, color) in entries.iter().copied().collect::<BTreeMap<u8, u32>>() {
            self.declared.insert(entry);
            // Entry 0 is transparent in an image.
            if entry != 0 {
                self.known.entry(color).or_insert(entry);
            }
        }
    }

    /// Entries that no palette gives, from the last ones: games written by hand use the first ones.
    fn free(&self) -> Vec<u8> {
        (1..255).rev().chain([255]).filter(|entry| !self.declared.contains(entry)).collect()
    }

    fn convert(&mut self, name: &str, picture: &Picture) -> Vec<u8> {
        let free = self.free();
        let before = self.added.len();
        let mut out = IMAGE_MAGIC.to_vec();
        out.extend((picture.width as u16).to_le_bytes());
        out.extend((picture.height as u16).to_le_bytes());
        for pixel in &picture.pixels {
            out.push(pixel.map_or(0, |color| {
                *self.known.entry(color).or_insert_with(|| {
                    self.added.push(color);
                    // Too many colors are refused at the end, when every file is counted.
                    free.get(self.added.len() - 1).copied().unwrap_or(0)
                })
            }));
        }
        self.users.push((name.into(), self.added.len() - before));
        out
    }

    /// The added colors: entry, red, green, blue.
    fn finish(&self) -> Result<Vec<u8>, String> {
        let free = self.free();
        if self.added.len() > free.len() {
            let users: Vec<String> = self.users.iter().map(|(name, count)| format!("{name} {count}")).collect();
            return Err(format!(
                "the PNG files have {} colors that are in no palette, {} entries are free. New colors of each file: {}",
                self.added.len(), free.len(), users.join(", ")
            ));
        }
        Ok(self.added.iter().zip(free).flat_map(|(color, entry)| (u32::from(entry) << 24 | color).to_be_bytes()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(color: png::ColorType, width: u32, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, width, (data.len() / color.samples()) as u32 / width);
        encoder.set_color(color);
        encoder.write_header().unwrap().write_image_data(data).unwrap();
        out
    }

    fn game(files: &[(&str, &[u8])]) -> Result<Pictures, String> {
        use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let folder = std::env::temp_dir().join(format!("cart-pictures-{}-{}", std::process::id(), NEXT.fetch_add(1, Relaxed)));
        fs::create_dir_all(&folder).unwrap();
        for (name, content) in files {
            fs::write(folder.join(name), content).unwrap();
        }
        let list = |end: &str| files.iter().map(|f| f.0.to_owned()).filter(|f| f.ends_with(end)).collect::<Vec<_>>();
        let result = read(&folder, &list(".txt"), &list(".png"));
        fs::remove_dir_all(&folder).unwrap();
        result
    }

    #[test]
    fn png_colors_use_the_palettes_then_free_entries() {
        let sprites = b"palette day 000000 111111 222222\npalette night from=day 254=ffffff 2=333333\nsheet a file=a.png size=2x1\nimage a.last frame=1";
        let picture = png(png::ColorType::Rgba, 2, &[
            0x22, 0x22, 0x22, 255, 9, 9, 9, 0, // entry 2 of the day, transparent
            0x33, 0x33, 0x33, 200, 0, 0, 0, 255, // entry 2 of the night, black is not the transparent entry 0
        ]);
        let gray = png(png::ColorType::Grayscale, 1, &[7]);
        let found = game(&[("sprites.txt", sprites), ("a.png", &picture), ("b.png", &gray)]).unwrap();
        assert_eq!(found.converted[0].1, b"FIMG\x02\0\x02\0\x02\0\x02\xfd");
        assert_eq!(found.converted[1], (PNG_COLORS.to_owned(), vec![253, 0, 0, 0]));
        assert_eq!(found.warnings.len(), 2, "{:?}", found.warnings);
        assert!(found.warnings[0].starts_with("b.png is not in the game"));
        assert_eq!(found.texts.len(), 1);
        let icon = decode(&found.icon("a:0").unwrap()).unwrap();
        assert_eq!((icon.width, icon.height, &icon.pixels[..]), (2, 1, &[Some(0x222222), None][..]));
        assert_eq!(decode(&found.icon("a.last").unwrap()).unwrap().pixels, [Some(0x222222), Some(0)]);
        assert_eq!(found.icon("b").unwrap_err(), "icon: no sheet is named \"b\"");
        assert_eq!(found.icon("a:2").unwrap_err(), "icon: sheet \"a\" has no image 2");
    }

    #[test]
    fn pictures_are_written_small_and_unchanged() {
        let few: Vec<Option<u32>> = (0..76800u32).map(|i| (i % 7 != 0).then_some(i / 320 % 9 * 0x1f)).collect();
        let many: Vec<Option<u32>> = (0..76800).map(Some).collect();
        let both: Vec<Option<u32>> = (0..76800).map(|i| (i > 9).then_some(i)).collect();
        for (pixels, limit) in [(few, 3000), (many, 60000), (both, 80000)] {
            let file = encode(320, 240, &pixels).unwrap();
            assert!(decode(&file).unwrap().pixels == pixels && file.len() < limit, "{} bytes", file.len());
        }
    }

    #[test]
    fn too_many_colors_and_wrong_sizes_are_refused() {
        let colors = |start: u8, count: u8| png(png::ColorType::Rgb, 1, &(0..count).flat_map(|i| [start, i, 0]).collect::<Vec<_>>());
        let sprites = b"sheet a file=a.png size=1x1\nsheet b file=b.png size=1x1";
        let error = |a: &[u8], b: &[u8]| game(&[("sprites.txt", sprites), ("a.png", a), ("b.png", b)]).err();
        assert_eq!(error(&colors(0, 200), &colors(1, 55)), None);
        assert_eq!(
            error(&colors(0, 200), &colors(1, 56)).unwrap(),
            "the PNG files have 256 colors that are in no palette, 255 entries are free. New colors of each file: a.png 200, b.png 56"
        );
        let wrong = game(&[("sprites.txt", b"\nsheet a file=a.png size=2x2"), ("a.png", &colors(0, 4))]).err();
        assert_eq!(wrong.unwrap(), "sprites.txt:2: a.png: a picture of 1x4 cannot be cut into images of 2x2");
        assert!(game(&[("sprites.txt", b"sheet a file=a.png size=1x1"), ("a.png", b"no")]).err().unwrap().starts_with("a.png: "));
    }
}
