//! The cover of a game, half its size and with few colors, for the list of the games. Read in the closed process: it comes from the cartridge.

use console_core::shell::{COVER_COLORS, COVER_HEIGHT, COVER_WIDTH, Cover};
use std::{collections::HashMap, io::Cursor};

type Rgb = [u8; 3];

/// Nothing for a file that is not a cover: the list then shows the title.
pub fn read(file: &[u8]) -> Option<Cover> {
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(file), png::Limits { bytes: 4 << 20 });
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = (COVER_WIDTH * 2, COVER_HEIGHT * 2);
    if (reader.info().width as usize, reader.info().height as usize) != (width, height) {
        return None;
    }
    let mut bytes = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut bytes).ok()?;
    let samples = info.color_type.samples();
    let pixel = |x: usize, y: usize| -> [u32; 3] {
        let from = &bytes[y * info.line_size + x * samples..];
        // Gray has one value for the three.
        std::array::from_fn(|channel| u32::from(from[if samples < 3 { 0 } else { channel }]))
    };
    let small: Vec<Rgb> = (0..COVER_WIDTH * COVER_HEIGHT).map(|index| {
        let (x, y) = (index % COVER_WIDTH * 2, index / COVER_WIDTH * 2);
        let four = [pixel(x, y), pixel(x + 1, y), pixel(x, y + 1), pixel(x + 1, y + 1)];
        std::array::from_fn(|channel| ((four.iter().map(|p| p[channel]).sum::<u32>() + 2) / 4) as u8)
    }).collect();
    Some(few_colors(&small))
}

/// Cuts the colors in groups, always the one that is the most spread, and keeps the average of each.
fn few_colors(pixels: &[Rgb]) -> Cover {
    let mut counts: HashMap<Rgb, u32> = HashMap::new();
    for pixel in pixels {
        *counts.entry(*pixel).or_default() += 1;
    }
    let mut colors: Vec<(Rgb, u32)> = counts.into_iter().collect();
    // A map has no order, and the same cover must always give the same picture.
    colors.sort_unstable();
    let mut groups = vec![colors];
    while groups.len() < COVER_COLORS {
        let Some((index, channel, _)) = groups.iter().enumerate().map(|(index, group)| {
            let (channel, spread) = widest(group);
            (index, channel, u64::from(spread) * group.iter().map(|c| u64::from(c.1)).sum::<u64>())
        }).filter(|(.., weight)| *weight > 0).max_by_key(|(.., weight)| *weight) else { break };
        let mut group = groups.swap_remove(index);
        group.sort_by_key(|(color, _)| color[channel]);
        let middle = group.iter().map(|c| u64::from(c.1)).sum::<u64>() / 2;
        let mut seen = 0;
        let cut = group.iter().position(|(_, count)| {
            seen += u64::from(*count);
            seen > middle
        }).unwrap_or(0).clamp(1, group.len() - 1);
        groups.push(group.split_off(cut));
        groups.push(group);
    }
    let mut numbers = HashMap::new();
    let colors = (0u8..).zip(&groups).map(|(number, group)| {
        numbers.extend(group.iter().map(|(color, _)| (*color, number)));
        let all: u64 = group.iter().map(|c| u64::from(c.1)).sum();
        (0..3).fold(0, |rgb, channel| {
            let sum: u64 = group.iter().map(|(color, count)| u64::from(color[channel]) * u64::from(*count)).sum();
            rgb << 8 | ((sum + all / 2) / all) as u32
        })
    }).collect();
    Cover { colors, pixels: pixels.iter().map(|pixel| numbers[pixel]).collect() }
}

/// The channel where the colors of a group are the furthest from each other, and how far.
fn widest(group: &[(Rgb, u32)]) -> (usize, u8) {
    (0..3).map(|channel| {
        let values = group.iter().map(|(color, _)| color[channel]);
        (channel, values.clone().max().unwrap_or(0) - values.min().unwrap_or(0))
    }).max_by_key(|(_, spread)| *spread).unwrap_or((0, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(width: usize, height: usize, pixel: impl Fn(usize, usize) -> Rgb) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgb);
        let bytes: Vec<u8> = (0..width * height).flat_map(|i| pixel(i % width, i / width)).collect();
        encoder.write_header().unwrap().write_image_data(&bytes).unwrap();
        out
    }

    #[test]
    fn a_cover_keeps_its_colors() {
        let two = read(&file(320, 240, |x, _| if x < 160 { [255, 0, 0] } else { [0, 0, 250] })).unwrap();
        assert!(two.is_whole() && two.colors.len() == 2);
        assert_eq!([0, 159].map(|x| two.colors[usize::from(two.pixels[x])]), [0xff0000, 0x0000fa]);
        let many = read(&file(320, 240, |x, y| [(x * 255 / 319) as u8, y as u8, ((x + y) / 3) as u8])).unwrap();
        assert!(many.is_whole() && many.colors.len() == COVER_COLORS);
        // Every pixel is near the one that it replaces.
        for (index, pixel) in many.pixels.iter().enumerate() {
            let (x, y) = (index % COVER_WIDTH * 2, index / COVER_WIDTH * 2);
            let rgb = many.colors[usize::from(*pixel)];
            assert!((x as i32 * 255 / 319 - (rgb >> 16) as i32).abs() < 40 && (y as i32 - (rgb >> 8 & 255) as i32).abs() < 40);
        }
    }

    #[test]
    fn another_file_is_not_a_cover() {
        let good = file(320, 240, |_, _| [1, 2, 3]);
        assert!(read(&good).is_some());
        assert!(read(&file(64, 64, |_, _| [0; 3])).is_none());
        for end in [0, 8, 40, good.len() / 2] {
            assert!(read(&good[..end]).is_none());
        }
    }
}
