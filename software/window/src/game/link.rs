//! The window's side: starts the process of the game, and waits for its answers without ever being stuck.

use super::{process::{PROCESS, SHARED_FD}, shared::{self, Shared}, wire::{self, Answer, MAX_ANSWER, Request}};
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
        let patience = if matches!(request, Request::Cart(_)) { OPENING } else { PATIENCE };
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
            let mut part = [0; 4096];
            let size = part.len().min(wanted - bytes.len());
            match self.from.read(&mut part[..size]) {
                Ok(0) | Err(_) => return Err(self.end()),
                Ok(count) => bytes.extend(&part[..count]),
            }
            if wanted == 4 && bytes.len() == 4 {
                let size = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
                if size == 0 || size > MAX_ANSWER {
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
