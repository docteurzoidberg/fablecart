//! Times of each frame and of each picture, in milliseconds, for `--report`.

use crate::{game::wire::Turn, pace::Pace, sdl::Sdl, speaker::Speaker};
use std::{fmt::Write, time::{Duration, Instant}};

pub struct Measures {
    started: Instant,
    pub opening: f64,
    computing: Vec<f64>,
    /// The way to the other process and back, without its own work.
    travel: Vec<f64>,
    drawing: Vec<f64>,
    showing: Vec<f64>,
    waiting: Vec<f64>,
    /// When each picture was given to the screen.
    shown: Vec<f64>,
    /// Frames computed so far, for each picture.
    up_to: Vec<f64>,
}

pub fn milliseconds(time: Duration) -> f64 {
    (time.as_secs_f64() * 1e6).round() / 1e3
}

impl Measures {
    pub fn new(opening: Duration) -> Self {
        let list = Vec::new;
        Self { started: Instant::now(), opening: milliseconds(opening), computing: list(), travel: list(), drawing: list(), showing: list(), waiting: list(), shown: list(), up_to: list() }
    }

    pub fn turn(&mut self, turn: &Turn, asked: Duration) {
        let [computing, drawing] = [turn.computing_ns, turn.drawing_ns].map(Duration::from_nanos);
        if turn.computed {
            self.computing.push(milliseconds(computing));
        }
        if turn.drawn {
            self.drawing.push(milliseconds(drawing));
        }
        self.travel.push(milliseconds(asked.saturating_sub(computing).saturating_sub(drawing)));
    }

    pub fn picture(&mut self, showing: Duration, waiting: Duration) {
        self.showing.push(milliseconds(showing));
        self.waiting.push(milliseconds(waiting));
        self.shown.push(milliseconds(self.started.elapsed()));
        self.up_to.push(self.computing.len() as f64);
    }

    /// As JSON. Every value is ours: only the names given by the system need care.
    pub fn report(&self, sdl: &Sdl, pace: &Pace, speaker: &Speaker) -> String {
        let about = sdl.describe();
        let word = |text: &str| text.chars().filter(|c| c.is_ascii_alphanumeric() || " .-_()".contains(*c)).collect::<String>();
        let mut out = format!(
            "{{\"computer\":{{\"video\":\"{}\",\"renderer\":\"{}\",\"vsync\":{},\"screen\":[{},{}],\"rate\":{},\"sound\":\"{}\"}},\n\"follows_screen\":{},\"seconds\":{},\"ready_ms\":{},\n\"sound\":{{\"gaps\":{},\"dropped\":{},\"waiting_ms\":{}}}",
            word(&about.video), word(&about.renderer), about.vsync, about.size.0, about.size.1, about.rate, word(&about.audio),
            pace.follows_screen, self.started.elapsed().as_secs_f64(), self.opening, speaker.gaps, speaker.dropped, speaker.average() / 48.0
        );
        let lists = [("times", &self.computing), ("travel", &self.travel), ("draws", &self.drawing), ("shows", &self.showing), ("waits", &self.waiting), ("shown", &self.shown), ("up_to", &self.up_to)];
        for (name, list) in lists {
            let numbers: Vec<String> = list.iter().map(f64::to_string).collect();
            let _ = write!(out, ",\n\"{name}\":[{}]", numbers.join(","));
        }
        out + "}\n"
    }
}
