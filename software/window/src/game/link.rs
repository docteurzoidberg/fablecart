//! The window's side: starts the process of the game, and waits for its answers without ever being stuck.

use crate::translated::Translated;
use console_core::shell::Cover;
use super::{process::{PROCESS, SHARED_FD}, shared::{self, Shared}, wire::{self, Answer, Card, MAX_ANSWER, MAX_CODE, MAX_STATE, Request}};
use std::{error::Error, io::Read, os::{fd::AsRawFd, unix::process::CommandExt}, process::{Child, ChildStdin, ChildStdout, Command, Stdio}, time::{Duration, Instant}};

/// The game process stops a stuck game by itself after ten seconds: longer than that, it is the process that is stuck.
const PATIENCE: Duration = Duration::from_secs(12);
/// Preparing a big game for the processor is long on a small computer, and the player can close the window meanwhile.
const OPENING: Duration = Duration::from_secs(90);
/// The window looks at its keys this often while it waits.
const LOOK: Duration = Duration::from_millis(50);

pub struct Link {
    child: Child,
    to: ChildStdin,
    from: ChildStdout,
    pub shared: Shared,
}

/// The program of the game process, without its environment. `trial` is `none`, except for the tests.
pub fn command(trial: &str) -> std::io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg0("fablecart-game").args([PROCESS, trial]).env_clear();
    Ok(command)
}

impl Link {
    pub fn start(trial: &str) -> Result<Self, Box<dyn Error>> {
        let fd = shared::create()?;
        let shared = Shared::open(&fd)?;
        let raw = fd.as_raw_fd();
        let mut command = command(trial)?;
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        // SAFETY: system calls only, between the copy of the process and the start of its program.
        unsafe {
            command.pre_exec(move || {
                // The copy stays open in the new program, unless it already has this number.
                let done = if raw == SHARED_FD { libc::fcntl(raw, libc::F_SETFD, 0) } else { libc::dup2(raw, SHARED_FD) };
                if done < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
            });
        }
        let mut child = command.spawn()?;
        let (to, from) = (child.stdin.take().expect("piped"), child.stdout.take().expect("piped"));
        Ok(Self { child, to, from, shared })
    }

    /// Sends a request and waits for its answer. `meanwhile` runs when it takes long, and says whether to go on.
    pub fn ask(&mut self, request: &Request, mut meanwhile: impl FnMut() -> bool) -> Result<Answer, String> {
        // A process that is gone is explained by the reading below.
        let _ = wire::send(&mut self.to, &request.encode());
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
            let mut ready = libc::pollfd { fd: self.from.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one description, which lives long enough.
            if unsafe { libc::poll(&mut ready, 1, LOOK.as_millis() as i32) } <= 0 {
                if begin.elapsed() > patience {
                    return Err("the game does not answer any more".into());
                }
                if !meanwhile() {
                    return Err(String::new());
                }
                continue;
            }
            // Never more than this message: what a hostile process sends in excess stays in the pipe.
            let mut part = [0; 65536];
            let size = part.len().min(wanted - bytes.len());
            match self.from.read(&mut part[..size]) {
                Ok(0) | Err(_) => return Err(self.end()),
                Ok(count) => bytes.extend(&part[..count]),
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

    fn end(&mut self) -> String {
        match self.child.wait() {
            Ok(status) => format!("the game process stopped: {status}"),
            Err(error) => format!("the game process stopped: {error}"),
        }
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
