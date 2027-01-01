//! Pictures described by the files of the cartridge: loading, freeing, and finding them by name.
//! The format is in `sprites_text`.

use std::sync::Arc;

use crate::{
    Kind, TURNS_PER_SECOND, work,
    Console, HEIGHT, Image, MAX_IMAGES, WIDTH,
    card::{self, CARD},
    default_palette,
    clip, font,
    planes::WINDOW,
    sections,
    sprites_text::{self, Cell, Files, Font, Model, PNG_COLORS, Picture, Pictures, Sheet, Tiles},
    state::Reader,
};

/// Pixels of all the images and fonts, and cubes of the models, one byte each.
pub const MAX_VIDEO_BYTES: usize = 4 * 1024 * 1024;
/// Largest zoom of a text.
pub const MAX_TEXT_ZOOM: i32 = 16;
/// Answer of `image` for a wrong name or number. -1 is an empty image.
pub const NO_IMAGE: i32 = -2;

/// Replacement of each color of an image.
pub(crate) type Table = Arc<[u8; 256]>;

struct Loaded {
    path: String,
    pictures: Pictures,
    /// Image number of each cell of each sheet, or -1 when the cell is empty.
    images: Vec<Vec<i32>>,
}

/// What `load_sprites` keeps. Pixels of sheets are in the images of the console.
#[derive(Default)]
pub(crate) struct Library {
    pub(crate) files: Arc<Files>,
    loaded: Vec<Loaded>,
}

impl Library {
    fn find<'a, T>(&'a self, kind: &str, list: impl Fn(&'a Pictures) -> &'a [T], name_of: impl Fn(&'a T) -> &'a str, name: &str) -> Result<(usize, usize, &'a T), String> {
        for (file, loaded) in self.loaded.iter().enumerate() {
            if let Some(position) = list(&loaded.pictures).iter().position(|item| name_of(item) == name) {
                return Ok((file, position, &list(&loaded.pictures)[position]));
            }
        }
        let known: Vec<&str> = self.loaded.iter().flat_map(|l| list(&l.pictures)).map(name_of).collect();
        if known.is_empty() {
            let files: Vec<&str> = self.loaded.iter().map(|l| l.path.as_str()).collect();
            let reason = if files.is_empty() { "call loadSprites / load_sprites first".into() } else { format!("there is none in {}", files.join(", ")) };
            return Err(format!("no {kind} is named \"{name}\": {reason}"));
        }
        Err(format!("no {kind} is named \"{name}\", known: {}", known.join(", ")))
    }

    fn sheet(&self, name: &str) -> Result<(&Sheet, &[i32]), String> {
        let (file, position, sheet) = self.find("sheet", |p| &p.sheets, |s| &s.name, name)?;
        Ok((sheet, &self.loaded[file].images[position]))
    }

    /// Animations are `SHEET.NAME`, a sheet alone is its first image. `elapsed` is in turns.
    pub(crate) fn animated(&self, name: &str, elapsed: i64) -> Result<i32, String> {
        if !name.contains('.') {
            return self.sheet(name).map(|(_, images)| images[0]);
        }
        let (file, _, animation) = self.find("animation or image", |p| &p.animations, |a| &a.name, name)?;
        let step = (elapsed.max(0) * i64::from(animation.speed) / i64::from(TURNS_PER_SECOND)) as usize;
        let count = animation.frames.len();
        let step = if animation.looped { step % count } else { step.min(count - 1) };
        Ok(self.loaded[file].images[animation.sheet][animation.frames[step]])
    }

    /// Numbers of the images of a sheet, or of an animation or image `SHEET.NAME`.
    fn numbers(&self, name: &str) -> Result<Vec<i32>, String> {
        if !name.contains('.') {
            return self.sheet(name).map(|(_, images)| images.to_vec());
        }
        let (file, _, animation) = self.find("animation or image", |p| &p.animations, |a| &a.name, name)?;
        Ok(animation.frames.iter().map(|f| self.loaded[file].images[animation.sheet][*f]).collect())
    }

    /// Position in its sheet of the image that a line names.
    fn named_image(&self, name: &str) -> Option<usize> {
        sprites_text::named_image(self.loaded.iter().flat_map(|l| &l.pictures.animations), name)
    }

    /// Colors of a palette. Entries that it does not give take their value of the start.
    fn palette(&self, name: &str) -> Result<[u32; 256], String> {
        self.find("palette", |p| &p.palettes, |p| &p.name, name)?;
        let find = |wanted: &str| self.loaded.iter().flat_map(|l| &l.pictures.palettes).find(|p| p.name == wanted);
        let mut palette = default_palette();
        for (entry, color) in sprites_text::palette_entries(name, &find, &png_colors(&self.files))? {
            palette[usize::from(entry)] = color;
        }
        Ok(palette)
    }

    fn tiles(&self, sheet: &str) -> Option<&Tiles> {
        self.loaded.iter().flat_map(|l| &l.pictures.tiles).find(|t| t.sheet == sheet)
    }

    fn font(&self, index: i32) -> Option<&Font> {
        usize::try_from(index).ok().and_then(|i| self.loaded.iter().flat_map(|l| &l.pictures.fonts).nth(i))
    }

    pub fn colors(&self, index: i32) -> Option<Table> {
        let mut lists = self.loaded.iter().flat_map(|l| &l.pictures.colors);
        usize::try_from(index).ok().and_then(|i| lists.nth(i)).map(|list| Arc::new(list.table))
    }

    fn model(&self, index: i32) -> Option<&Model> {
        usize::try_from(index).ok().and_then(|i| self.loaded.iter().flat_map(|l| &l.pictures.models).nth(i))
    }

    /// The cubes of a model, with one of the lists of materials, or with its own.
    fn cubes(&self, model: i32, materials: i32) -> Result<Vec<u8>, String> {
        let model = self.model(model).ok_or_else(|| format!("model {model} does not exist"))?;
        let mut lists = self.loaded.iter().flat_map(|l| &l.pictures.materials);
        let materials = match usize::try_from(materials) {
            Ok(index) => lists.nth(index).ok_or_else(|| format!("materials {materials} do not exist"))?,
            Err(_) => self.find("materials", |p| &p.materials, |m| &m.name, &model.materials)?.2,
        };
        sprites_text::colored_cubes(model, materials)
    }

    /// Position of an item among all those of its kind, for the functions that only take numbers.
    fn index<T>(&self, list: impl Fn(&Pictures) -> &[T], (file, position): (usize, usize)) -> i32 {
        (self.loaded[..file].iter().map(|l| list(&l.pictures).len()).sum::<usize>() + position) as i32
    }

    /// First color of a texture, then the numbers of the images of its top and of its sides.
    fn texture(&self, index: i32, part: i32) -> Option<i32> {
        let texture = usize::try_from(index).ok().and_then(|i| self.loaded.iter().flat_map(|l| &l.pictures.textures).nth(i))?;
        match part {
            0 => Some(i32::from(texture.color)),
            1 => self.animated(&texture.top, 0).ok(),
            2 => self.animated(&texture.side, 0).ok(),
            _ => None,
        }
    }

    fn other_bytes(&self) -> usize {
        self.loaded.iter().map(|l| other_bytes(&l.pictures)).sum()
    }

    /// Name of the sheet that uses this image.
    fn owner(&self, image: i32) -> Option<&str> {
        self.loaded.iter().find_map(|l| {
            let position = l.images.iter().position(|images| images.contains(&image))?;
            Some(l.pictures.sheets[position].name.as_str())
        })
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend((self.loaded.len() as u32).to_le_bytes());
        for loaded in &self.loaded {
            out.extend((loaded.path.len() as u32).to_le_bytes());
            out.extend(loaded.path.as_bytes());
            let images: Vec<i32> = loaded.images.concat();
            out.extend((images.len() as u32).to_le_bytes());
            out.extend(images.iter().flat_map(|i| i.to_le_bytes()));
        }
    }

    /// Only names and image numbers are saved: the files of the cartridge give the rest.
    pub fn read(reader: &mut Reader<'_>, files: Arc<Files>) -> Option<Self> {
        let mut library = Self { files, loaded: vec![] };
        for _ in 0..reader.u32()? {
            let length = reader.u32()? as usize;
            let path = std::str::from_utf8(reader.take(length)?).ok()?.to_owned();
            let count = (reader.u32()? as usize).checked_mul(4)?;
            let images = reader.take(count)?.as_chunks::<4>().0.iter().map(|i| i32::from_le_bytes(*i)).collect::<Vec<_>>();
            if library.loaded.iter().any(|l| l.path == path) || images.iter().any(|i| !(-1..MAX_IMAGES as i32).contains(i)) {
                return None;
            }
            let pictures = sprites_text::parse(&path, &library.files).ok()?;
            if library.loaded.iter().map(|l| l.pictures.described).sum::<usize>() + pictures.described > sprites_text::MAX_DESCRIBED {
                return None;
            }
            let mut rest = images.as_slice();
            let mut per_sheet = Vec::new();
            for sheet in &pictures.sheets {
                let (own, next) = rest.split_at_checked(sheet.cells.len())?;
                per_sheet.push(own.to_vec());
                rest = next;
            }
            if !rest.is_empty() {
                return None;
            }
            library.loaded.push(Loaded { path, pictures, images: per_sheet });
        }
        Some(library)
    }
}

fn cell_bytes<'a>(cells: impl Iterator<Item = &'a Cell>) -> usize {
    cells.flatten().map(|c| c.pixels.len()).sum()
}

/// Fonts and models: what a file keeps besides its images.
fn other_bytes(pictures: &Pictures) -> usize {
    cell_bytes(pictures.fonts.iter().flat_map(|f| &f.glyphs).map(|g| &g.1)) + pictures.models.iter().map(|m| m.cubes.len()).sum::<usize>()
}

/// Files of a cartridge that `load_sprites` may need: not the scripts, nor the sounds.
pub fn picture_files(cart: &[u8]) -> Arc<Files> {
    let wanted = |path: &str| path.ends_with(".txt") || path.ends_with(".png") || path == PNG_COLORS;
    let found = sections::packed(cart, sections::RESOURCE_PREFIX).filter(|(path, _)| wanted(path));
    let mut files: Files = found.map(|(path, content)| (path.to_owned(), content.to_vec())).collect();
    sections::expand(&mut files);
    Arc::new(files)
}

fn utf8(bytes: &[u8]) -> std::borrow::Cow<'_, str> {
    String::from_utf8_lossy(bytes)
}

impl Console {
    /// Gives the files of the cartridge to a new console.
    pub fn insert_cartridge(&mut self, files: Arc<Files>) {
        for (entry, color) in png_colors(&files) {
            self.palette[usize::from(entry)] = color;
        }
        self.players = players(&files);
        self.mouse.refused = refuses_mouse(&files);
        self.log_refused = refuses_log(&files);
        self.pace.fps = fps(&files);
        (self.languages, self.language) = (languages(&files), 0);
        self.library.files = files;
    }

    pub(crate) fn video_bytes(&self) -> usize {
        self.images.iter().map(|i| i.pixels.len()).sum::<usize>() + self.library.other_bytes()
    }

    pub(crate) fn answer<T>(&mut self, result: Result<T, String>, failure: T) -> T {
        result.unwrap_or_else(|message| {
            self.last_error = message;
            failure
        })
    }

    /// Loads a sprite file of the cartridge. Loading it twice does nothing. Returns -1 when it is wrong.
    pub fn load_sprites(&mut self, path: &[u8]) -> i32 {
        let result = self.try_load_sprites(&utf8(path)).map(|()| 0);
        self.answer(result, -1)
    }

    fn try_load_sprites(&mut self, path: &str) -> Result<(), String> {
        if self.library.loaded.iter().any(|l| l.path == path) {
            return Ok(());
        }
        if !sprites_text::is_sprite_file(path) {
            return Err(format!("the name of a sprite file ends with sprites.txt, got \"{path}\""));
        }
        let pictures = sprites_text::parse(path, &self.library.files)?;
        for name in pictures.names() {
            if let Some(other) = self.library.loaded.iter().find(|l| l.pictures.names().contains(&name)) {
                return Err(format!("{path}: {} \"{}\" is already defined in {}", name.0, name.1, other.path));
            }
        }
        if self.library.loaded.iter().map(|l| l.pictures.textures.len()).sum::<usize>() + pictures.textures.len() > sprites_text::MAX_TEXTURES {
            return Err(format!("{path}: at most {} textures at the same time. Free a file with unloadSprites / unload_sprites", sprites_text::MAX_TEXTURES));
        }
        let new_bytes = other_bytes(&pictures) + cell_bytes(pictures.sheets.iter().flat_map(|s| &s.cells));
        let bytes = self.video_bytes() + new_bytes;
        if bytes > MAX_VIDEO_BYTES {
            return Err(format!("{path}: the video memory is full: {} KB needed, the limit is {} KB. Free a file with unloadSprites / unload_sprites", bytes.div_ceil(1024), MAX_VIDEO_BYTES / 1024));
        }
        let described = self.library.loaded.iter().map(|l| l.pictures.described).sum::<usize>() + pictures.described;
        if described > sprites_text::MAX_DESCRIBED {
            return Err(format!("{path}: with the files that are already loaded, {}. Free a file with unloadSprites / unload_sprites", sprites_text::too_many(described)));
        }
        let mut images = Vec::new();
        let mut taken: Vec<bool> = self.images.iter().map(|i| i.width > 0).collect();
        for sheet in &pictures.sheets {
            let wanted = sheet.cells.iter().flatten().count();
            let free = free_images(&taken, wanted).ok_or_else(|| self.images_are_full(path, &sheet.name, wanted, &taken))?;
            for image in &free {
                taken[*image] = true;
            }
            let mut free = free.into_iter();
            images.push(sheet.cells.iter().map(|c| if c.is_some() { free.next().map_or(-1, |i| i as i32) } else { -1 }).collect::<Vec<_>>());
        }
        for (sheet, images) in pictures.sheets.iter().zip(&images) {
            for (cell, image) in sheet.cells.iter().zip(images) {
                if let Some(Picture { width, height, pixels }) = cell {
                    self.images[*image as usize] = Image { width: *width, height: *height, pixels: pixels.clone() };
                    // Reading the file takes more time than keeping the image.
                    self.work.add(Kind::LoadImage, work::image_loaded(pixels.len()) * 20);
                }
            }
        }
        self.library.loaded.push(Loaded { path: path.to_owned(), pictures, images });
        Ok(())
    }

    fn images_are_full(&self, path: &str, sheet: &str, wanted: usize, taken: &[bool]) -> String {
        let mut users: Vec<String> = Vec::new();
        let mut in_sheets = 0;
        for loaded in &self.library.loaded {
            for (sheet, images) in loaded.pictures.sheets.iter().zip(&loaded.images) {
                let count = images.iter().filter(|i| **i >= 0).count();
                in_sheets += count;
                users.push(format!("{} {count}", sheet.name));
            }
        }
        let others = self.images.iter().filter(|i| i.width > 0).count().saturating_sub(in_sheets);
        users.push(format!("loadImage {others}"));
        let free = taken.iter().filter(|t| !**t).count();
        format!("{path}: sheet \"{sheet}\" needs {wanted} images, {free} are free out of {MAX_IMAGES}. Loaded before this file: {}", users.join(", "))
    }

    /// Frees the images of a sprite file, and forgets its names.
    pub fn unload_sprites(&mut self, path: &[u8]) -> i32 {
        let path = utf8(path);
        let Some(position) = self.library.loaded.iter().position(|l| l.path == path) else {
            self.warn(&format!("unloading \"{path}\" does nothing: it is not loaded"));
            return 0;
        };
        for image in self.library.loaded.remove(position).images.concat() {
            if let Some(image) = usize::try_from(image).ok().and_then(|i| self.images.get_mut(i)) {
                *image = Image::default();
            }
        }
        0
    }

    /// Number of an image of a sheet, or of an animation or image `SHEET.NAME`. -1 when it is empty, `NO_IMAGE` when it does not exist.
    pub fn sheet_image(&mut self, sheet: &[u8], index: i32) -> i32 {
        self.count(Kind::Other, work::NAME);
        let name = utf8(sheet);
        let result = self.library.numbers(&name).and_then(|images| {
            let image = usize::try_from(index).ok().and_then(|i| images.get(i)).copied();
            image.ok_or_else(|| format!("image {index} does not exist: \"{name}\" has {} images, from 0 to {}", images.len(), images.len() - 1))
        });
        self.answer(result, NO_IMAGE)
    }

    /// Image that shows an animation started at frame `since`, or the first image of a sheet.
    pub fn animation_image(&mut self, name: &[u8], since: i32) -> i32 {
        self.count(Kind::Other, work::NAME);
        let result = self.library.animated(&utf8(name), self.turns_since(since.into()));
        self.answer(result, NO_IMAGE)
    }

    /// Number of a color list, for `sprite_full` and `plane_colors`. -1 when it does not exist.
    pub fn color_list(&mut self, name: &[u8]) -> i32 {
        self.count(Kind::Other, work::NAME);
        let library = &self.library;
        let result = library.find("color list", |p| &p.colors, |c| &c.name, &utf8(name)).map(|(f, p, _)| library.index(|p| &p.colors, (f, p)));
        self.answer(result, -1)
    }

    /// Number of a font, for `text_font`. -1 when it does not exist.
    pub fn font(&mut self, name: &[u8]) -> i32 {
        self.count(Kind::Other, work::NAME);
        let library = &self.library;
        let result = library.find("font", |p| &p.fonts, |f| &f.name, &utf8(name)).map(|(f, p, _)| library.index(|p| &p.fonts, (f, p)));
        self.answer(result, -1)
    }

    /// Replaces the whole palette. Entries that the palette does not give take their value of the start.
    pub fn use_palette(&mut self, name: &[u8]) -> i32 {
        self.show_palette(self.library.palette(&utf8(name)))
    }

    /// Replaces the whole palette by a mix of two others: 0 is the first one, 1 the second one.
    pub fn mix_palettes(&mut self, from: &[u8], to: &[u8], part: f32) -> i32 {
        // Whole steps, so that every machine finds the same colors. NaN gives 0.
        let part = (part.clamp(0.0, 1.0) * 256.0) as u32;
        let mixed = self.library.palette(&utf8(from)).and_then(|from| {
            let to = self.library.palette(&utf8(to))?;
            Ok(std::array::from_fn(|entry| sprites_text::mix(from[entry], to[entry], part)))
        });
        self.show_palette(mixed)
    }

    fn show_palette(&mut self, palette: Result<[u32; 256], String>) -> i32 {
        self.count(Kind::Other, work::PALETTE);
        let result = palette.map(|colors| self.palette = colors).map(|()| 0);
        self.answer(result, -1)
    }

    /// Entry of the palette that a name stands for, or -1.
    pub fn color(&mut self, name: &[u8]) -> i32 {
        self.count(Kind::Other, work::NAME);
        let result = self.library.find("color", |p| &p.named_colors, |c| &c.name, &utf8(name)).map(|(_, _, color)| i32::from(color.entry));
        self.answer(result, -1)
    }

    /// Shows a whole plane with a color list, or as it is with -1.
    pub fn plane_colors(&mut self, plane: i32, colors: i32) {
        if !self.known_colors("plane_colors", colors) {
            return;
        }
        let table = self.library.colors(colors);
        if let Some(plane) = self.known_plane("plane_colors", plane) {
            plane.set_colors(table);
        }
    }

    /// Turns a plane into a map of the cartridge. Returns its columns, and its rows in the high 16 bits.
    pub fn show_map(&mut self, plane: i32, name: &[u8]) -> i32 {
        let result = self.try_show_map(plane, &utf8(name));
        self.answer(result, -1)
    }

    fn try_show_map(&mut self, plane: i32, name: &str) -> Result<i32, String> {
        if !(0..=WINDOW as i32).contains(&plane) {
            return Err(format!("plane {plane} does not exist: use 0 to 3, or {WINDOW} for WINDOW"));
        }
        let (_, _, map) = self.library.find("map", |p| &p.maps, |m| &m.name, name)?;
        let (sheet, images) = self.library.sheet(&map.sheet)?;
        let tiles = sprites_text::map_images(map, sheet, self.library.tiles(&map.sheet), &|name| self.library.named_image(name))?;
        let (columns, rows, size) = (map.columns as i32, map.rows as i32, sheet.size.map_or(8, |s| s.0 as i32));
        let cells: Vec<u8> = tiles.iter().flat_map(|tile| (tile.map_or(-1, |t| images[t]) as i16).to_le_bytes()).collect();
        let plane = &mut self.planes[plane as usize];
        plane.set_tiles(columns, rows, size);
        plane.set_map(&cells);
        self.count(Kind::Other, cells.len() as u64 * 20);
        Ok(columns | rows << 16)
    }

    /// Column and row, one byte each, of every cell that has this character in the file of a map.
    pub fn map_cells(&mut self, name: &[u8], letter: i32) -> Option<Vec<u8>> {
        let result = self.library.find("map", |p| &p.maps, |m| &m.name, &utf8(name)).and_then(|(_, _, map)| {
            let letter = u32::try_from(letter).ok().and_then(char::from_u32).ok_or("a map has characters, such as \"L\"")?;
            let known = letter == '.' || self.library.tiles(&map.sheet).is_some_and(|t| t.legend.iter().any(|(l, _)| *l == letter));
            if !known {
                return Err(format!("\"{letter}\" is not a tile of map \"{}\": it is not on the line tiles {}", map.name, map.sheet));
            }
            let cells = map.letters.iter().enumerate().filter(|(_, l)| **l == letter);
            Ok((map.letters.len(), cells.flat_map(|(i, _)| [(i % map.columns) as u8, (i / map.columns) as u8]).collect()))
        });
        self.count(Kind::Other, work::NAME + result.as_ref().map_or(0, |(size, _)| *size as u64 * 6));
        self.answer(result.map(|(_, cells)| Some(cells)), None)
    }

    /// Number of a model, for `model_size` and `read_model`. -1 when it does not exist.
    pub fn model(&mut self, name: &[u8]) -> i32 {
        self.count(Kind::Other, work::NAME);
        let library = &self.library;
        let result = library.find("model", |p| &p.models, |m| &m.name, &utf8(name)).map(|(f, p, _)| library.index(|p| &p.models, (f, p)));
        self.answer(result, -1)
    }

    /// Number of a list of materials, for `read_model`. -1 when it does not exist.
    pub fn materials(&mut self, name: &[u8]) -> i32 {
        self.count(Kind::Other, work::NAME);
        let library = &self.library;
        let result = library.find("materials", |p| &p.materials, |m| &m.name, &utf8(name)).map(|(f, p, _)| library.index(|p| &p.materials, (f, p)));
        self.answer(result, -1)
    }

    /// Cubes of a model to the right, then to the back, then down, 8 bits each. 0 when it does not exist.
    pub fn model_size(&self, model: i32) -> i32 {
        self.library.model(model).map_or(0, |m| (m.size[0] | m.size[1] << 8 | m.size[2] << 16) as i32)
    }

    /// The cubes of a model: layers from the top, rows from the front, then from left to right. Each one is the first of the
    /// 8 colors of its material, or 0 for an empty place. With -1, the materials are those of the model.
    pub fn read_model(&mut self, model: i32, materials: i32) -> Option<Vec<u8>> {
        let result = self.library.cubes(model, materials).map(Some);
        self.count(Kind::Other, result.as_ref().ok().and_then(Option::as_ref).map_or(0, |cubes| cubes.len() as u64 * 8));
        self.answer(result, None)
    }

    /// The textures loaded, one after the other: first of the 8 colors that one covers (part 0), number of the image of its top
    /// (1) or of its sides (2). -1 after the last one.
    pub fn texture(&self, index: i32, part: i32) -> i32 {
        self.library.texture(index, part).unwrap_or(-1)
    }

    /// Writes with a font of the cartridge, or with the usual one when `font` is -1. (x, y) is the top left corner of
    /// the first character, without the accents of the usual font. With a color of -1, the characters of a font of the
    /// cartridge keep their own colors, which `colors`, a number given by `color_list`, may replace.
    #[allow(clippy::too_many_arguments)]
    pub fn text_full(&mut self, bytes: &[u8], x: i32, y: i32, color: i32, font: i32, zoom: i32, colors: i32) {
        let message = utf8(bytes);
        let found = self.library.font(font);
        if found.is_none() && font != -1 {
            return self.warn(&format!("text \"{message}\": font {font} does not exist"));
        }
        // With a font of the cartridge, -1 keeps the colors of its characters.
        let keeps = color == -1 && found.is_some();
        if !keeps && !(0..=255).contains(&color) {
            return self.warn(&format!("text \"{message}\" is not written: color {color} does not exist, use 0 to 255, or -1 with a font of the game"));
        }
        if !(1..=MAX_TEXT_ZOOM).contains(&zoom) {
            return self.warn(&format!("text \"{message}\" is not written: its zoom is a whole number from 1 to {MAX_TEXT_ZOOM}, got {zoom}"));
        }
        if !self.known_colors("text", colors) {
            return;
        }
        let found = self.library.font(font);
        let known = |c: char| found.map_or_else(|| font::glyph(c).is_some(), |f| c == ' ' || f.glyphs.iter().any(|g| g.0 == c));
        if let Some(missing) = message.chars().find(|c| !known(*c)) {
            let text = match found {
                Some(font) => format!("text \"{message}\": font \"{}\" has no character {missing:?}", font.name),
                None => format!("text \"{message}\": the font has no character {missing:?}"),
            };
            self.warn(&text);
        }
        if colors >= 0 && color != -1 {
            self.warn(&format!("text \"{message}\": a list of colors needs a color of -1, which keeps the colors of the characters"));
        }
        if self.canvas("text").is_none() {
            return;
        }
        let table = self.library.colors(colors).filter(|_| color == -1);
        let font = self.library.font(font);
        let Some(canvas) = self.planes[self.target].pixels() else { return };
        let mut dots = 0;
        let mut dot = |x: i64, y: i64, color: u8| {
            dots += 1;
            let (x0, x1) = clip(x.clamp(i32::MIN.into(), i32::MAX.into()) as i32, zoom, WIDTH);
            let (y0, y1) = clip(y.clamp(i32::MIN.into(), i32::MAX.into()) as i32, zoom, HEIGHT);
            for row in y0..y1 {
                canvas[row * WIDTH + x0..row * WIDTH + x1].fill(color);
            }
        };
        let side = zoom as usize;
        let (left, top, zoom) = (i64::from(x), i64::from(y), i64::from(zoom));
        for (position, character) in message.chars().enumerate() {
            let position = position as i64;
            let Some(font) = font else {
                let top = top - font::ABOVE as i64 * zoom;
                for (row, bits) in font::glyph(character).unwrap_or(font::MISSING).into_iter().enumerate() {
                    for column in (0..font::WIDTH).filter(|c| bits & (0b100 >> c) != 0) {
                        dot(left + (position * font::ADVANCE as i64 + column as i64) * zoom, top + row as i64 * zoom, color as u8);
                    }
                }
                continue;
            };
            let Some(glyph) = font.glyphs.iter().find(|g| g.0 == character).and_then(|g| g.1.as_ref()) else { continue };
            for (index, pixel) in glyph.pixels.iter().enumerate().filter(|(_, p)| **p != 0) {
                let own = table.as_ref().map_or(*pixel, |t| t[usize::from(*pixel)]);
                let (column, row) = ((index % glyph.width) as i64, (index / glyph.width) as i64);
                dot(left + (position * font.width as i64 + column) * zoom, top + row * zoom, if color == -1 { own } else { color as u8 });
            }
        }
        let points = message.chars().count() as u64 * work::CHARACTER + dots * work::dot(side);
        self.count(Kind::Text, points);
    }

    /// An image loaded by its number over one of a sheet is most often a mistake.
    pub(crate) fn check_owner(&mut self, image: i32) {
        if let Some(sheet) = self.library.owner(image) {
            let message = format!("image {image} replaces one of sheet \"{sheet}\": sheets take the last free numbers, use the first ones");
            self.warn(&message);
        }
    }
}

/// The highest run of free images, so that the numbers of a sheet follow each other, or any free ones.
fn free_images(taken: &[bool], wanted: usize) -> Option<Vec<usize>> {
    if wanted == 0 {
        return Some(vec![]);
    }
    let run = (0..=taken.len().checked_sub(wanted)?).rev().find(|start| taken[*start..start + wanted].iter().all(|t| !t));
    if let Some(start) = run {
        return Some((start..start + wanted).collect());
    }
    let mut free: Vec<usize> = (0..taken.len()).rev().filter(|i| !taken[*i]).take(wanted).collect();
    free.reverse();
    (free.len() == wanted).then_some(free)
}

fn card(files: &Files) -> Option<card::Card> {
    files.get(CARD).map(|text| card::played(&utf8(text)))
}

/// Players that `cart.txt` announces, or 0 without this file.
pub(crate) fn players(files: &Files) -> u32 {
    card(files).map_or(0, |card| card.players)
}

/// Languages of the texts of the game, those of `cart.txt`.
pub(crate) fn languages(files: &Files) -> Vec<String> {
    card(files).map_or(Vec::new(), |card| card.languages)
}

/// Frames per second that `cart.txt` asks for.
pub(crate) fn fps(files: &Files) -> u32 {
    card(files).map_or(TURNS_PER_SECOND, |card| card.fps)
}

/// `cart.txt` exists, and does not say `mouse=yes`.
pub(crate) fn refuses_mouse(files: &Files) -> bool {
    card(files).is_some_and(|card| !card.mouse)
}

/// `cart.txt` exists, and does not say `debug=yes`.
pub(crate) fn refuses_log(files: &Files) -> bool {
    card(files).is_some_and(|card| !card.debug)
}

/// Colors that the PNG files add to every palette.
pub fn png_colors(files: &Files) -> Vec<(u8, u32)> {
    let bytes = files.get(PNG_COLORS).map(Vec::as_slice).unwrap_or_default();
    bytes.as_chunks::<4>().0.iter().map(|[entry, r, g, b]| (*entry, u32::from_be_bytes([0, *r, *g, *b]))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{decode, encode};

    const SPRITES: &str = "palette day 000000 111111 222222\npalette night from=day 2=0000ff\n\
        colors red 0 5 6\nsheet hero file=hero.txt size=8x8\nimage hero.last frame=2\nanim hero.walk frames=0,2 speed=30\nanim hero.jump frames=2,0 speed=60 loop=no\n\
        font big file=font.txt size=2x2 chars=\"AB\"\nmap one file=one.txt sheet=hero\ntiles hero \"#\"=0 \"e\"=1 \"S\"=.";

    fn image(pixel: char) -> String {
        format!("{}\n", pixel.to_string().repeat(8)).repeat(8) + "\n"
    }

    fn files() -> Arc<Files> {
        let list = [
            ("sprites.txt", SPRITES.to_owned()),
            ("hero.txt", image('1') + &image('.') + &image('2')),
            ("font.txt", "12 .3\n1. ..".to_owned()),
            ("one.txt", "#e.\n..#".to_owned()),
            ("two.sprites.txt", "sheet foe file=hero.txt size=8x8".to_owned()),
            (PNG_COLORS, "\u{9}\u{1}\u{2}\u{3}".to_owned()),
        ];
        Arc::new(list.into_iter().map(|(name, text)| (name.to_owned(), text.into_bytes())).collect())
    }

    fn console() -> Console {
        let mut console = Console::new();
        console.insert_cartridge(files());
        assert_eq!(console.load_sprites(b"sprites.txt"), 0, "{}", console.last_error);
        console
    }

    #[test]
    fn sheets_take_the_last_images_and_give_them_back() {
        let mut console = console();
        assert_eq!([0, 1, 2, 3].map(|i| console.sheet_image(b"hero", i)), [1022, -1, 1023, NO_IMAGE]);
        assert_eq!(console.last_error, "image 3 does not exist: \"hero\" has 3 images, from 0 to 2");
        assert_eq!([console.sheet_image(b"hero.last", 0), console.sheet_image(b"hero.jump", 1), console.sheet_image(b"hero.last", 1)], [1023, 1022, NO_IMAGE]);
        assert_eq!(console.load_sprites(b"two.sprites.txt"), 0);
        assert_eq!(console.sheet_image(b"foe", 0), 1020);
        console.unload_sprites(b"sprites.txt");
        assert_eq!((console.sheet_image(b"hero", 0), console.image_size(1022)), (NO_IMAGE, 0));
        assert_eq!(console.last_error, "no sheet is named \"hero\", known: foe");
        assert_eq!(console.font(b"big"), -1);
        assert_eq!(console.last_error, "no font is named \"big\": there is none in two.sprites.txt");
        for image in 0..1020 {
            console.load_image(image, 1, 1, &[1]);
        }
        console.load_image(1022, 1, 1, &[1]);
        assert_eq!(console.load_sprites(b"sprites.txt"), -1);
        assert_eq!(console.last_error, "sprites.txt: sheet \"hero\" needs 2 images, 1 are free out of 1024. Loaded before this file: foe 2, loadImage 1021");
        assert_eq!(console.load_sprites(b"three.sprites.txt"), -1);
    }

    #[test]
    fn animations_follow_the_frames() {
        let mut console = console();
        let mut seen = Vec::new();
        for _ in 0..5 {
            seen.push((console.animation_image(b"hero.walk", 0), console.animation_image(b"hero.jump", 2)));
            console.end_frame();
        }
        assert_eq!(seen, [(1022, 1023), (1022, 1023), (1023, 1023), (1023, 1022), (1022, 1022)]);
        assert_eq!(console.animation_image(b"hero", i32::MIN), 1022);
        assert_eq!(console.animation_image(b"hero.fly", 0), NO_IMAGE);
        assert!(console.last_error.contains("known: hero.last, hero.walk, hero.jump"));
    }

    #[test]
    fn palettes_lists_fonts_and_maps_are_found_by_name() {
        let mut console = console();
        assert_eq!(console.palette[9], 0x010203);
        console.set_color(100, 0);
        assert_eq!(console.use_palette(b"night"), 0);
        assert_eq!((console.palette[1], console.palette[2], console.palette[9]), (0x111111, 0x0000ff, 0x010203));
        assert_eq!(console.palette[100], default_palette()[100]);
        assert_eq!(console.use_palette(b"dusk"), -1);

        let red = console.color_list(b"red");
        assert_eq!((red, console.color_list(b"blue")), (0, -1));
        console.sprite_full(1022, 0, 0, 0, 3, 0.0, 1.0, 0, 0, 0, red);
        console.sprite_full(1022, 50, 50, 1, 3, 90.0, 1.0, 5, 0, 0, red);
        let big = console.font(b"big");
        console.text_full(b"A B?", 10, 0, 7, big, 1, -1);
        console.text_full(b"A", 20, 0, -1, big, 1, -1);
        console.end_frame();
        let at = |c: &Console, x: usize, y: usize| c.screen()[y * WIDTH + x];
        assert_eq!((at(&console, 0, 0), at(&console, 46, 46), at(&console, 53, 53), at(&console, 54, 50)), (5, 5, 5, 0));
        assert_eq!([10, 11, 14, 15, 20, 21].map(|x| at(&console, x, 0)), [7, 7, 0, 7, 1, 2]);
        assert!(console.take_log().contains("font \"big\" has no character '?'"));

        assert_eq!(console.show_map(1, b"one"), 3 | 2 << 16);
        assert_eq!([(0, 0), (1, 0), (2, 1)].map(|(x, y)| console.tile(1, x, y)), [1022, -1, 1022]);
        assert_eq!([('#', Some(vec![0, 0, 2, 1])), ('S', Some(vec![])), ('.', Some(vec![2, 0, 0, 1, 1, 1])), ('?', None)].map(|(l, cells)| console.map_cells(b"one", l as i32) == cells), [true; 4]);
        assert!(console.last_error.contains("\"?\" is not a tile of map \"one\""));
        assert_eq!((console.map_cells(b"two", 35), console.map_cells(b"one", -1)), (None, None));
        console.draw_to(0);
        console.clear(0);
        console.plane_colors(1, red);
        console.end_frame();
        assert_eq!(at(&console, 0, 0), 5);
    }

    #[test]
    fn texts_grow_and_change_colors() {
        let mut console = console();
        let (big, red) = (console.font(b"big"), console.color_list(b"red"));
        let row = |c: &mut Console, y: usize| {
            c.end_frame();
            c.screen()[y * WIDTH..][..8].to_vec()
        };
        console.text_full(b"A", 0, 0, -1, big, 2, red);
        assert_eq!([row(&mut console, 1), row(&mut console, 2)], [[5, 5, 6, 6, 0, 0, 0, 0], [5, 5, 0, 0, 0, 0, 0, 0]]);
        console.clear(0);
        console.text_full(b"A", 0, 4, 9, -1, 1, -1);
        let small = (0..12).map(|y| row(&mut console, y)).collect::<Vec<_>>();
        console.clear(0);
        console.text(b"A", 0, 4, 9);
        assert_eq!((0..12).map(|y| row(&mut console, y)).collect::<Vec<_>>(), small);
        assert!(console.take_log().is_empty());
        console.text_full(b"AB", i32::MAX, i32::MIN, 3, big, 16, red);
        console.text_full(b"AB", i32::MIN, i32::MAX, -1, big, 16, -1);
        console.text_full(b"AB", 0, 0, -1, -1, 1, -1);
        console.text_full(b"AB", 0, 0, 3, 7, 1, -1);
        let log = console.take_log();
        assert!(log.contains("needs a color of -1") && log.contains("color -1 does not exist") && log.contains("font 7 does not exist"), "{log}");
    }

    #[test]
    fn palettes_are_mixed_and_colors_have_names() {
        let mut console = Console::new();
        let text = "palette day 000000 111111 navy=65:204060 last=80:0a0b0c\npalette night from=day tint=ff8000 1=ffffff navy=000080\ncolors blue all=navy";
        let files = Files::from([("sprites.txt".to_owned(), text.as_bytes().to_vec())]);
        console.insert_cartridge(Arc::new(files));
        assert_eq!(console.load_sprites(b"sprites.txt"), 0, "{}", console.last_error);
        assert_eq!((console.color(b"navy"), console.color(b"last"), console.color(b"gold")), (65, 80, -1));
        assert_eq!(console.last_error, "no color is named \"gold\", known: navy, last");
        assert_eq!(console.mix_palettes(b"day", b"night", 0.0), 0);
        assert_eq!([1, 65, 80].map(|i| console.palette[i]), [0x111111, 0x204060, 0x0a0b0c]);
        console.mix_palettes(b"day", b"night", 0.5);
        assert_eq!([1, 65].map(|i| console.palette[i]), [0x888888, 0x102070]);
        console.mix_palettes(b"day", b"night", 9.0);
        assert_eq!([1, 65, 80].map(|i| console.palette[i]), [0xffffff, 0x000080, 0x0a0600]);
        console.mix_palettes(b"day", b"night", f32::NAN);
        assert_eq!(console.palette[1], 0x111111);
        assert_eq!(console.mix_palettes(b"day", b"dusk", 0.0), -1);
    }

    #[test]
    fn models_are_read_with_their_materials() {
        let mut console = Console::new();
        let text = "materials ship r=80 y=88\nmaterials foe r=8 y=16\nmaterials half r=8\nmodel drone file=drone.txt size=2x1 materials=ship";
        let files = Files::from([("sprites.txt".to_owned(), text.as_bytes().to_vec()), ("drone.txt".to_owned(), b"r.\nry".to_vec())]);
        console.insert_cartridge(Arc::new(files));
        assert_eq!(console.load_sprites(b"sprites.txt"), 0, "{}", console.last_error);
        assert_eq!((console.model(b"drone"), console.model(b"bomber")), (0, -1));
        assert_eq!(console.last_error, "no model is named \"bomber\", known: drone");
        assert_eq!((console.model_size(0), console.model_size(1), console.model_size(-1)), (2 | 1 << 8 | 2 << 16, 0, 0));
        assert_eq!(console.read_model(0, -1), Some(vec![80, 0, 80, 88]));
        let foe = console.materials(b"foe");
        assert_eq!(console.read_model(0, foe), Some(vec![8, 0, 8, 16]));
        assert_eq!((console.read_model(0, 2), console.read_model(0, 9), console.read_model(i32::MIN, 0)), (None, None, None));
        assert_eq!(console.video_bytes(), 4);
    }

    #[test]
    fn textures_are_listed() {
        let mut console = Console::new();
        let text = "palette day grass=17:shades(5fae45)\nsheet b file=b.txt\nimage b.top frame=0\nimage b.side frame=1\ntexture grass top=b.top side=b.side";
        let files = Files::from([("sprites.txt".to_owned(), text.as_bytes().to_vec()), ("b.txt".to_owned(), b"oooo\noooo\noooo\noooo\n\nnnnn\nnnnn\nnnnn\nnnnn".to_vec())]);
        console.insert_cartridge(Arc::new(files));
        assert_eq!(console.texture(0, 0), -1);
        assert_eq!(console.load_sprites(b"sprites.txt"), 0, "{}", console.last_error);
        let side = console.sheet_image(b"b.side", 0);
        assert_eq!([0, 1, 2, 3, -1].map(|part| console.texture(0, part)), [17, console.sheet_image(b"b.top", 0), side, -1, -1]);
        assert_eq!((console.texture(1, 0), console.texture(i32::MIN, 0), console.texture(i32::MAX, 2)), (-1, -1, -1));
    }

    #[test]
    fn origins_stay_in_place() {
        let mut console = Console::new();
        // One marked pixel in the bottom right corner.
        let mut pixels = [0; 16];
        pixels[15] = 9;
        console.load_image(0, 4, 4, &pixels);
        let mut at = |flags, angle, origin, x, y| {
            console.sprite_full(0, 100, 100, flags, 3, angle, 1.0, origin, x, y, -1);
            console.end_frame();
            let found = console.screen().iter().position(|p| *p == 9).unwrap();
            (found % WIDTH, found / WIDTH)
        };
        assert_eq!(at(0, 0.0, 0, 0, 0), (103, 103));
        let grid: Vec<_> = (1..=9).map(|origin| at(0, 0.0, origin, 0, 0)).collect();
        let expected: Vec<_> = [103, 101, 99].into_iter().flat_map(|y| [103, 101, 99].map(|x| (x, y))).collect();
        assert_eq!(grid, expected);
        assert_eq!(at(0, 0.0, 10, 1, 1), (102, 102));
        // The point is mirrored with the image, and stays in place when the image turns.
        assert_eq!(at(1, 0.0, 10, 1, 0), (97, 103));
        assert_eq!(at(0, 90.0, 9, 0, 0), (100, 99));
        assert_eq!(at(0, 90.0, 0, 0, 0), (100, 103));
        assert_eq!(at(0, 90.0, 1, 0, 0), (96, 103));
        // An odd size: the pixel in the middle is at the position.
        console.load_image(1, 5, 5, &[7; 25]);
        console.sprite_full(1, 100, 100, 0, 3, 0.0, 1.0, 5, 0, 0, -1);
        console.end_frame();
        assert_eq!(console.screen().iter().position(|p| *p == 7).unwrap() % WIDTH, 98);
        console.sprite_full(0, i32::MIN, i32::MAX, 3, 99, 45.0, 9.0, 10, i32::MIN, i32::MAX, 77);
        console.sprite_full(0, i32::MIN, i32::MAX, 3, 99, 0.0, 1.0, 10, i32::MAX, i32::MIN, 77);
        console.end_frame();
    }

    #[test]
    fn a_state_finds_its_files_again() {
        let mut console = console();
        console.load_sprites(b"two.sprites.txt");
        console.unload_sprites(b"sprites.txt");
        console.load_sprites(b"sprites.txt");
        console.use_palette(b"night");
        console.show_map(1, b"one");
        console.plane_colors(1, 0);
        console.end_frame();
        let file = encode(1, &console, &[]);
        let mut again = decode(1, &file, &files()).unwrap().console;
        for console in [&mut console, &mut again] {
            console.sprite_full(1022, 9, 9, 0, 3, 0.0, 1.0, 0, 0, 0, -1);
            console.end_frame();
        }
        assert_eq!(again.frame_hash(), console.frame_hash());
        assert_eq!(again.sheet_image(b"hero", 2), console.sheet_image(b"hero", 2));
        assert_eq!(again.use_palette(b"day"), 0);
        assert!(decode(1, &file, &Arc::default()).is_err());
    }
}
