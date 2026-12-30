//! How long each frame lasts, from its work and never from a time: a game slows down at the same place on every machine.
//!
//! The console counts in turns, 60 a second. A frame takes one turn, or two for a game that chose 30 frames a second. Work above the
//! load of 100 percent is carried over: lighter frames pay it back, and the game waits for one more turn each time that a whole
//! one is owed. The picture stays still while the game waits, and the sound goes on.

use crate::{Console, FULL_LOAD, state::Reader};

pub const TURNS_PER_SECOND: u32 = 60;
/// Work of a frame that never ends, in turns: two seconds.
const FROZEN: u32 = 2 * TURNS_PER_SECOND;
/// Seconds that the first call, `init`, may last: it often computes images.
const START: u64 = 10;
/// Points of a call into the game after which it is stopped.
pub const MOST_POINTS: u64 = FROZEN as u64 * FULL_LOAD;
/// Points that `init` may use above those.
pub const MORE_TO_START: u64 = START * TURNS_PER_SECOND as u64 * FULL_LOAD - MOST_POINTS;

/// What the console says when it stops such a game in `place`.
pub fn frozen_message(place: &str) -> String {
    let seconds = if place == "init" { START } else { u64::from(FROZEN / TURNS_PER_SECOND) };
    format!("timeout: the work would last more than {seconds} seconds, in {place}")
}

pub(crate) struct Pace {
    /// Frames per second that the game chose.
    pub fps: u32,
    /// Work not paid back yet, always less than a turn.
    late: u64,
    /// Turns before the next frame.
    waiting: u32,
}

impl Default for Pace {
    fn default() -> Self {
        Self { fps: TURNS_PER_SECOND, late: 0, waiting: 0 }
    }
}

impl Pace {
    fn turns(&self) -> u32 {
        TURNS_PER_SECOND / self.fps
    }

    fn settle(&mut self, points: u64) {
        let turns = self.turns();
        let owed = (self.late + points.min(MOST_POINTS)).saturating_sub(u64::from(turns) * FULL_LOAD);
        self.late = owed % FULL_LOAD;
        self.waiting = turns - 1 + (owed / FULL_LOAD) as u32;
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend(self.late.to_le_bytes());
        out.extend(self.waiting.to_le_bytes());
    }

    pub fn read(reader: &mut Reader, fps: u32) -> Option<Self> {
        let (late, waiting) = (reader.u64()?, reader.u32()?);
        (late < FULL_LOAD && waiting <= FROZEN + 1).then_some(Self { fps, late, waiting })
    }
}

impl Console {
    /// Host side: gives the work of the frame that just ended, of the game and of the console for it. `waiting` then has its answer.
    pub fn settle(&mut self, points: u64) {
        self.pace.settle(points);
    }

    /// Turns since a frame, when none of them waited: the speed of an animation is the same for a game with 30 frames a second.
    pub(crate) fn turns_since(&self, frame: i64) -> i64 {
        (i64::from(self.frame) - frame) * i64::from(self.pace.turns())
    }

    /// Host side: turns to pass with `wait` before the next frame.
    pub fn waiting(&self) -> u32 {
        self.pace.waiting
    }

    /// Host side: one turn without the game. Only the sound goes on.
    pub fn wait(&mut self) {
        self.pace.waiting = self.pace.waiting.saturating_sub(1);
        // Never counted: the game did not ask for it.
        self.sound.render();
    }

    /// Points of a load of 100 percent in one frame of this game.
    pub fn full_load(&self) -> u64 {
        u64::from(self.pace.turns()) * FULL_LOAD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Turns that these loads take, in percent.
    fn turns(fps: u32, loads: impl IntoIterator<Item = u64>) -> Vec<u32> {
        let mut pace = Pace { fps, ..Pace::default() };
        let mut turns = |load| {
            pace.settle(load * FULL_LOAD / 100);
            pace.waiting + 1
        };
        loads.into_iter().map(&mut turns).collect()
    }

    #[test]
    fn a_heavy_frame_is_paid_back_by_light_ones() {
        assert_eq!(turns(60, [100, 100, 0, 100]), [1, 1, 1, 1]);
        assert_eq!(turns(60, [180, 60, 60, 180]), [1, 1, 1, 1]);
        assert_eq!(turns(60, [180, 120, 100]), [1, 2, 1]);
        assert_eq!(turns(60, [1627]), [16]);
        // Light frames are not saved for later.
        assert_eq!(turns(60, [0, 0, 0, 200]), [1, 1, 1, 2]);
    }

    #[test]
    fn a_game_always_too_heavy_slows_down_by_as_much() {
        for (load, expected) in [(105, 6300), (150, 9000), (300, 18_000)] {
            let total: u32 = turns(60, std::iter::repeat_n(load, 6000)).iter().sum();
            assert!(total.abs_diff(expected) <= 1, "{load}: {total}");
        }
    }

    #[test]
    fn thirty_frames_a_second_have_twice_the_work() {
        assert_eq!(turns(30, [200, 0, 250, 250]), [2, 2, 2, 3]);
    }

    #[test]
    fn a_wait_ends_and_absurd_work_does_not_overflow() {
        let mut console = Console::new();
        console.settle(u64::MAX);
        assert!(console.waiting() <= FROZEN);
        for _ in 0..200 {
            console.wait();
        }
        assert_eq!(console.waiting(), 0);
    }

    #[test]
    fn a_damaged_state_is_refused() {
        let bytes = |late: u64, waiting: u32| [&late.to_le_bytes()[..], &waiting.to_le_bytes()].concat();
        assert!(Pace::read(&mut Reader(&bytes(5, 3)), 60).is_some_and(|p| p.late == 5 && p.waiting == 3));
        assert!(Pace::read(&mut Reader(&bytes(FULL_LOAD, 0)), 60).is_none());
        assert!(Pace::read(&mut Reader(&bytes(0, u32::MAX)), 60).is_none());
    }
}
