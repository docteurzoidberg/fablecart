//! The cover of a game, half its size and with few colors, for the list of the games. Read in the closed process: it comes from the cartridge.

use console_core::shell::{COVER_COLORS, COVER_HEIGHT, COVER_WIDTH, Cover};
use std::io::Cursor;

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
    let pixel = |x: usize, y: usize| {
        let from = &bytes[y * info.line_size + x * samples..];
        // Gray has one value for the three.
        std::array::from_fn(|channel| from[if samples < 3 { 0 } else { channel }])
    };
    Some(Cover::half(pixel, COVER_COLORS))
}

#[cfg(test)]
mod tests {
    use super::*;

    type Rgb = [u8; 3];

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
