//! Makes a picture with few colors, for the covers, the pictures of the states and the game behind its menu.

use super::{COVER_HEIGHT, COVER_WIDTH, Cover};
use std::collections::HashMap;

pub type Rgb = [u8; 3];

impl Cover {
    /// Half the size of a screen, which `pixel` gives.
    pub fn half(pixel: impl Fn(usize, usize) -> Rgb, most: usize) -> Self {
        let small: Vec<Rgb> = (0..COVER_WIDTH * COVER_HEIGHT).map(|index| {
            let (x, y) = (index % COVER_WIDTH * 2, index / COVER_WIDTH * 2);
            let four = [pixel(x, y), pixel(x + 1, y), pixel(x, y + 1), pixel(x + 1, y + 1)];
            std::array::from_fn(|channel| ((four.iter().map(|p| u32::from(p[channel])).sum::<u32>() + 2) / 4) as u8)
        }).collect();
        Self::reduce(&small, most)
    }

    /// Cuts the colors in groups, `most` at most and never more than 256, always the one that is the most spread, and keeps the average of each.
    pub fn reduce(pixels: &[Rgb], most: usize) -> Self {
        let mut counts: HashMap<Rgb, u32> = HashMap::new();
        for pixel in pixels {
            *counts.entry(*pixel).or_default() += 1;
        }
        let mut colors: Vec<(Rgb, u32)> = counts.into_iter().collect();
        // A map has no order, and the same picture must always give the same result.
        colors.sort_unstable();
        let mut groups = vec![colors];
        while groups.len() < most.min(256) {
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
        let colors = (0u8..=255).zip(&groups).filter(|(_, group)| !group.is_empty()).map(|(number, group)| {
            numbers.extend(group.iter().map(|(color, _)| (*color, number)));
            let all: u64 = group.iter().map(|c| u64::from(c.1)).sum();
            (0..3).fold(0, |rgb, channel| {
                let sum: u64 = group.iter().map(|(color, count)| u64::from(color[channel]) * u64::from(*count)).sum();
                rgb << 8 | ((sum + all / 2) / all) as u32
            })
        }).collect();
        Self { colors, pixels: pixels.iter().map(|pixel| numbers[pixel]).collect() }
    }
}

/// The channel where the colors of a group are the furthest from each other, and how far.
fn widest(group: &[(Rgb, u32)]) -> (usize, u8) {
    (0..3).map(|channel| {
        let values = group.iter().map(|(color, _)| color[channel]);
        (channel, values.clone().max().unwrap_or(0) - values.min().unwrap_or(0))
    }).max_by_key(|(_, spread)| *spread).unwrap_or((0, 0))
}
