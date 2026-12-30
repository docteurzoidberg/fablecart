//! The process of the game: wasmtime, the console and the cartridge. It gives its rights up before it reads the first byte of
//! the cartridge.

use crate::{probe, sandbox, shared::Shared, wire::{self, Answer, MAX_CART, PICTURE_BYTES, Request, Turn}};
use console_core::{card, resources};
use headless::machine::Machine;
use std::{error::Error, io::{self, Stdin, Stdout}, os::fd::{FromRawFd, OwnedFd}, path::Path, time::Instant};

/// Where the window puts the shared memory.
pub const SHARED_FD: i32 = 3;
/// First argument of this process.
pub const PROCESS: &str = "--game-process";
/// The frame on which the trials go wrong.
const WRONG: u32 = 60;

/// Never comes back.
pub fn main(trial: &str, rest: &[String]) -> ! {
    // SAFETY: closes what the window did not mean to give, before anything is opened here.
    unsafe { libc::syscall(libc::SYS_close_range, SHARED_FD + 1, libc::c_uint::MAX, 0) };
    if trial == "probe" || trial == "probe-free" {
        report(trial == "probe", rest);
    }
    // SAFETY: the window put it there.
    let shared = Shared::open(&unsafe { OwnedFd::from_raw_fd(SHARED_FD) });
    let mut wires = Wires { from: io::stdin(), to: io::stdout() };
    let result = shared.map_err(Into::into).and_then(|shared| {
        sandbox::enter()?;
        play(&mut wires, &shared, trial)
    });
    if let Err(error) = result {
        // Nobody listens any more when the window is gone.
        let _ = wires.answer(&Answer::Failed(error.to_string()));
    }
    std::process::exit(0);
}

fn report(closed: bool, rest: &[String]) -> ! {
    // SAFETY: asks who started this process.
    let window = unsafe { libc::getppid() };
    let (folder, port) = (Path::new(&rest[0]), rest[1].parse().expect("a port"));
    println!("closed in: {}", if closed { sandbox::enter().expect("a sandbox") } else { "nothing".into() });
    for (name, result) in probe::attempts(folder, port, window) {
        println!("{} {name}{}", if result.is_ok() { "DONE   " } else { "refused" }, result.err().map(|e| format!(": {e}")).unwrap_or_default());
    }
    std::process::exit(0);
}

struct Wires {
    from: Stdin,
    to: Stdout,
}

impl Wires {
    fn request(&mut self) -> Result<Request, Box<dyn Error>> {
        let bytes = wire::receive(&mut self.from, MAX_CART + 64)?;
        Request::decode(&bytes).ok_or_else(|| "unknown request".into())
    }

    fn answer(&mut self, answer: &Answer) -> io::Result<()> {
        wire::send(&mut self.to, &answer.encode())
    }
}

fn play(wires: &mut Wires, shared: &Shared, trial: &str) -> Result<(), Box<dyn Error>> {
    let Request::Cart { counted, bytes: cart } = wires.request()? else { return Err("the cartridge comes first".into()) };
    let files = resources(&cart);
    let text = files.get(card::CARD).and_then(|bytes| std::str::from_utf8(bytes).ok()).unwrap_or_default();
    let card = card::parse(text).unwrap_or_else(|_| card::Card { players: 1, ..Default::default() });
    let mut machine = Machine::new(&cart, counted)?;
    let console = &mut machine.live.store.data_mut().console;
    // Only the reports of the other host read these lists: they would grow for ever.
    console.sound.events = None;
    console.watched = None;
    wires.answer(&Answer::Ready { title: card.title, id: card.id, players: card.players })?;
    let Request::Start { save } = wires.request()? else { return Err("the save comes second".into()) };
    if let Some(save) = save {
        machine.live.store.data_mut().console.insert_save(&save);
    }
    machine.init()?;
    wires.answer(&Answer::Started)?;

    let mut rgba = vec![0; PICTURE_BYTES];
    let mut undrawn = false;
    loop {
        let Request::Turn { buttons, mouse, draw } = wires.request()? else { return Err("only turns come now".into()) };
        let mut turn = Turn { computed: machine.console().waiting() == 0, ..Default::default() };
        let begin = Instant::now();
        if turn.computed {
            machine.compute(buttons, mouse)?;
            machine.messages.clear();
            undrawn = true;
        } else {
            machine.live.store.data_mut().console.wait();
        }
        turn.computing_ns = begin.elapsed().as_nanos() as u64;
        turn.frame = machine.console().frame() as u32;
        if turn.frame == WRONG {
            go_wrong(trial, wires);
        }
        shared.write_sound(machine.console().sound.output());
        let console = &mut machine.live.store.data_mut().console;
        if draw && undrawn {
            let begin = Instant::now();
            console.draw_picture();
            console.write_rgba(&mut rgba);
            shared.write_picture(&rgba);
            turn.drawing_ns = begin.elapsed().as_nanos() as u64;
            (turn.drawn, undrawn) = (true, false);
        }
        turn.save = console.new_save().map(<[u8]>::to_vec);
        wires.answer(&Answer::Turn(turn))?;
    }
}

/// What a broken or hostile game process could do to the window.
fn go_wrong(trial: &str, wires: &mut Wires) {
    match trial {
        "crash" => std::process::abort(),
        "hang" => loop {
            std::hint::spin_loop();
        },
        "garbage" => drop(wire::send(&mut wires.to, &[0xff; 300])),
        "endless" => drop(io::Write::write_all(&mut wires.to, &u32::MAX.to_le_bytes())),
        "half" => {
            drop(io::Write::write_all(&mut wires.to, &[200, 0, 0, 0, 1]).and_then(|()| io::Write::flush(&mut wires.to)));
            std::thread::sleep(std::time::Duration::from_secs(1000));
        }
        _ => {}
    }
}
