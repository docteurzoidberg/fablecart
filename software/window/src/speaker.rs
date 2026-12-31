//! Follows the clock of the sound card: a short queue, played at most 0.5% faster or slower. Same rules as `web/speaker-worklet.js`.

use console_core::BLOCK;

const MOST_WAITING: usize = 6 * BLOCK;

pub struct Speaker {
    target: usize,
    average: f64,
    started: bool,
    dropping: bool,
    /// Place of the next sample to play, after the last one of the previous block.
    position: f64,
    last: [i16; 2],
    pub gaps: u32,
    pub dropped: u32,
}

impl Speaker {
    pub fn new() -> Self {
        Self { target: 2 * BLOCK, average: 2.0 * BLOCK as f64, started: false, dropping: false, position: 0.0, last: [0; 2], gaps: 0, dropped: 0 }
    }

    /// The game rests: the queue may become empty without being a gap.
    pub fn rest(&mut self) {
        self.started = false;
    }

    pub fn average(&self) -> f64 {
        self.average
    }

    /// The samples to add to a queue where `waiting` pairs already are.
    pub fn block(&mut self, block: &[i16], waiting: usize) -> Vec<i16> {
        let mut out = Vec::with_capacity(block.len() + self.target * 2 + 16);
        if waiting == 0 {
            if self.started {
                self.gaps += 1;
                self.target = (self.target + BLOCK / 2).min(MOST_WAITING);
            }
            self.started = true;
            self.average = self.target as f64;
            // The queue begins at its usual length.
            out.resize((self.target - BLOCK) * 2, 0);
        } else {
            self.average += (waiting as f64 + BLOCK as f64 - self.average) * 0.02;
        }
        // After a stop of the sound card, the queue goes back to its usual length at once.
        self.dropping = waiting > if self.dropping { self.target } else { self.target + 4 * BLOCK };
        if self.dropping {
            self.dropped += 1;
            self.average = self.target as f64;
            return Vec::new();
        }
        let drift = (self.average - self.target as f64) / 48_000.0;
        let speed = 1.0 + drift.clamp(-0.005, 0.005);
        let count = (block.len() / 2) as f64;
        let sample = |index: usize, side: usize| if index == 0 { self.last[side] } else { block[(index - 1) * 2 + side] };
        while self.position < count {
            let (index, part) = (self.position as usize, self.position.fract());
            for side in 0..2 {
                let (a, b) = (f64::from(sample(index, side)), f64::from(sample(index + 1, side)));
                out.push((a + (b - a) * part) as i16);
            }
            self.position += speed;
        }
        self.position -= count;
        self.last = [block[block.len() - 2], block[block.len() - 1]];
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_queue_keeps_its_length() {
        for rate in [59.9, 60.0, 60.2] {
            let (mut speaker, mut waiting) = (Speaker::new(), 0.0f64);
            for frame in 0..20_000 {
                waiting += speaker.block(&[0; BLOCK * 2], waiting as usize).len() as f64 / 2.0;
                waiting -= 48_000.0 / rate;
                assert!(waiting > 0.0, "{rate}: empty at frame {frame}");
                assert!(waiting < 5.0 * BLOCK as f64, "{rate}: {waiting} at frame {frame}");
            }
            assert_eq!((speaker.gaps, speaker.dropped), (0, 0), "{rate}");
        }
    }

    #[test]
    fn a_hole_makes_the_queue_longer() {
        let mut speaker = Speaker::new();
        let first = speaker.block(&[7; BLOCK * 2], 0).len();
        assert!(speaker.block(&[7; BLOCK * 2], 0).len() > first);
        assert_eq!(speaker.gaps, 1);
    }
}
