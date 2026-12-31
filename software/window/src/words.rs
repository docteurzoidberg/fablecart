//! Dates as the menus tell them, where the player lives.

use crate::{library, screen::Screen};

const DAY: u64 = 24 * 60 * 60;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// `Dec 28`, or a word for the last two days.
pub fn day(screen: &Screen, time: u64) -> String {
    let now = library::now();
    let date = |time| screen.sdl.date(time).0;
    let (year, month, number) = date(time);
    if date(time) == date(now) {
        "today".into()
    } else if date(time) == date(now.saturating_sub(DAY)) {
        "yesterday".into()
    } else {
        let month = MONTHS.get((month - 1) as usize).copied().unwrap_or_default();
        if year == date(now).0 { format!("{month} {number}") } else { format!("{month} {number} {year}") }
    }
}

/// `Dec 28 21:40`.
pub fn moment(screen: &Screen, time: u64) -> String {
    let (hour, minute) = screen.sdl.date(time).1;
    format!("{} {hour:02}:{minute:02}", day(screen, time))
}
