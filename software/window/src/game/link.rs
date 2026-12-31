//! The window's side: starts the process of the game, and waits for its answers without ever being stuck.

use crate::translated::Translated;
use console_core::shell::Cover;
use super::{shared::Shared, system::{Process, Read}, wire::{self, Answer, Card, MAX_ANSWER, MAX_CODE, MAX_STATE, Request}};
use std::{error::Error, io, path::PathBuf, time::{Duration, Instant}};

/// The game process stops a stuck game by itself after ten seconds: longer than that, it is the process that is stuck.
const PATIENCE: Duration = Duration::from_secs(12);
/// Preparing a big game for the processor is long on a small computer, and the player can close the window meanwhile.
const OPENING: Duration = Duration::from_secs(90);
/// The window looks at its keys this often while it waits.
const LOOK: Duration = Duration::from_millis(50);

pub struct Link {
    process: Process,
    pub shared: Shared,
}

/// The program of the game process, beside this one.
pub fn program() -> io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name(format!("fablecart-game{}", std::env::consts::EXE_SUFFIX)))
}

impl Link {
    /// `trial` is `none`, except for the tests.
    pub fn start(trial: &str) -> Result<Self, Box<dyn Error>> {
        let (program, shared) = (program()?, Shared::create()?);
        let process = Process::spawn(&program, &[trial], &shared.0).map_err(|e| format!("{}: {e}", program.display()))?;
        Ok(Self { process, shared })
    }

    /// Sends a request and waits for its answer. `meanwhile` runs when it takes long, and says whether to go on.
    pub fn ask(&mut self, request: &Request, mut meanwhile: impl FnMut() -> bool) -> Result<Answer, String> {
        // A process that is gone is explained by the reading below.
        let _ = wire::send(self.process.to(), &request.encode());
        let begin = Instant::now();
        let patience = if matches!(request, Request::Cart(_) | Request::Known { .. } | Request::Open) { OPENING } else { PATIENCE };
        let most = MAX_ANSWER + match request {
            Request::Known { .. } => MAX_CODE,
            Request::Save => MAX_STATE,
            _ => 0,
        };
        let mut bytes: Vec<u8> = Vec::new();
        let mut wanted = 4;
        loop {
            // Never more than this message: a hostile process may send more.
            let missing = wanted - bytes.len();
            match self.process.read(&mut bytes, missing, LOOK) {
                Read::Some => {}
                Read::End => return Err(format!("the game process stopped: {}", self.process.end())),
                Read::Nothing if begin.elapsed() > patience => return Err("the game does not answer any more".into()),
                Read::Nothing if !meanwhile() => return Err(String::new()),
                Read::Nothing => continue,
            }
            if wanted == 4 && bytes.len() == 4 {
                let size = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
                if size == 0 || size > most {
                    return Err("the game process sent a wrong answer".into());
                }
                wanted += size;
            }
            if wanted > 4 && bytes.len() == wanted {
                return match Answer::decode(&bytes[4..]) {
                    Some(Answer::Failed(why)) => Err(why),
                    Some(answer) => Ok(answer),
                    None => Err("the game process sent a wrong answer".into()),
                };
            }
        }
    }

    /// Gives the cartridge, with its translations that are kept, and keeps the others. The code of the game has not run yet: what the process
    /// gives here can serve another game.
    pub fn load(&mut self, cart: &[u8], kept: Option<&Translated>, mut meanwhile: impl FnMut() -> bool) -> Result<(), String> {
        let wrong = || "the game process sent a wrong answer".to_owned();
        let Answer::Programs(names) = self.ask(&Request::Cart(cart.to_vec()), &mut meanwhile)? else { return Err(wrong()) };
        let codes = names.iter().map(|name| kept?.get(name)).collect();
        let Answer::Translated(new) = self.ask(&Request::Known { codes, keep: kept.is_some() }, &mut meanwhile)? else { return Err(wrong()) };
        for (name, code) in names.iter().zip(&new) {
            if let (Some(kept), Some(code)) = (kept, code) {
                // The game opens all the same, as slowly the next time.
                kept.keep(name, code).unwrap_or_else(|e| eprintln!("the translated game cannot be kept: {e}"));
            }
        }
        Ok(())
    }

    /// What a cartridge says of itself. The process ends with it.
    pub fn card(&mut self, cart: Vec<u8>) -> Result<Card, String> {
        match self.ask(&Request::Card(cart), || true)? {
            Answer::Card(card) => Ok(card),
            _ => Err("the game process sent a wrong answer".into()),
        }
    }

    /// The cover in this file, or nothing when it is not one. The process ends with it.
    pub fn cover(&mut self, file: Vec<u8>) -> Result<Option<Cover>, String> {
        match self.ask(&Request::Cover(file), || true)? {
            Answer::Card(card) => Ok(card.cover),
            _ => Err("the game process sent a wrong answer".into()),
        }
    }
}
