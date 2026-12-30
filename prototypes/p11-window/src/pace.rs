//! How many frames to compute before the next picture.
//!
//! The console has 60 frames a second, a screen may have 59.9 of them, or 144. With a clock alone, a screen close to 60 sometimes
//! gets no new frame, then two. When the screen is that close, one frame follows each of its pictures: the speed changes by
//! less than half a percent, and the sound follows.

const FRAME: f64 = 1.0 / 60.0;
/// Farther from 60 than this, the clock decides.
const CLOSE: f64 = 0.005;
const PICTURES_TO_LEARN: u32 = 60;
/// After a longer stop, the game does not catch up.
const MOST: u32 = 4;

#[derive(Default)]
pub struct Pace {
    /// Time that no frame has used yet, in seconds.
    late: f64,
    pictures: u32,
    seconds: f64,
    frames: u32,
    pub follows_screen: bool,
}

impl Pace {
    /// `elapsed` is the time since the last call, one call per picture, in seconds.
    pub fn frames(&mut self, elapsed: f64) -> u32 {
        let nearest = (elapsed / FRAME).round() as u32;
        if (1..=MOST).contains(&nearest) {
            self.pictures += 1;
            self.seconds += elapsed;
            self.frames += nearest;
            if self.pictures == PICTURES_TO_LEARN {
                let ratio = self.seconds / (f64::from(self.frames) * FRAME);
                let follows = (ratio - 1.0).abs() < CLOSE;
                if follows && !self.follows_screen {
                    self.late = 0.0;
                }
                self.follows_screen = follows;
                (self.pictures, self.seconds, self.frames) = (0, 0.0, 0);
            }
            if self.follows_screen {
                return nearest;
            }
        } else if elapsed < FRAME / 2.0 {
            // Faster than the frames: a screen of 144 Hz, or one that does not make the program wait.
            self.follows_screen = false;
            (self.pictures, self.seconds, self.frames) = (0, 0.0, 0);
        }
        self.late += elapsed;
        let ready = (self.late / FRAME) as u32;
        if ready > MOST {
            self.late = 0.0;
            return MOST;
        }
        self.late -= f64::from(ready) * FRAME;
        ready
    }

    /// Seconds before the next frame, for a screen that does not make the program wait.
    pub fn wait(&self) -> f64 {
        if self.follows_screen { 0.0 } else { FRAME - self.late }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(rate: f64, pictures: usize) -> (u32, usize) {
        let mut pace = Pace::default();
        let list: Vec<u32> = (0..pictures).map(|i| pace.frames(1.0 / rate + if i % 2 == 0 { 0.001 } else { -0.001 })).collect();
        // Once the pace is known.
        (list.iter().sum(), list[100..].iter().filter(|n| **n != 1).count())
    }

    #[test]
    fn a_screen_close_to_60_gets_a_frame_for_each_picture() {
        for rate in [59.9, 60.0, 60.2] {
            assert_eq!(total(rate, 6000).1, 0, "{rate}");
        }
    }

    #[test]
    fn other_screens_keep_the_speed() {
        for rate in [30.0, 50.0, 75.0, 144.0] {
            let frames = total(rate, (rate * 100.0) as usize).0;
            assert!((5990..=6010).contains(&frames), "{rate}: {frames}");
        }
    }

    #[test]
    fn a_long_stop_is_not_caught_up() {
        let mut pace = Pace::default();
        assert_eq!(pace.frames(10.0), MOST);
        assert_eq!(pace.frames(0.001), 0);
    }
}
