//! The process of the game: wasmtime, the console and the cartridge. It gives its rights up before it reads the first byte of
//! the cartridge.

use super::{cover, sandbox, shared::Shared, wire::{self, Answer, Card, MAX_CART, MAX_CODE, PICTURE_BYTES, Request, Turn}};
use console_core::{card, prepare, resources, sprites_text::Files};
use native::machine::{Machine, Opening};
use std::{error::Error, io::{self, Stdin, Stdout}, os::fd::{FromRawFd, OwnedFd}, time::Instant};

/// Where the window puts the shared memory.
pub const SHARED_FD: i32 = 3;
/// First argument of this process.
pub const PROCESS: &str = "--game-process";

/// The name of its cover in a cartridge.
const COVER: &str = "*cover.png";

/// Never comes back. `trial` and `rest` are for the tests.
pub fn main(trial: &str, rest: &[String]) -> ! {
    // SAFETY: closes what the window did not mean to give, before anything is opened here.
    unsafe { libc::syscall(libc::SYS_close_range, SHARED_FD + 1, libc::c_uint::MAX, 0) };
    #[cfg(feature = "trials")]
    super::trials::report(trial, rest);
    #[cfg(not(feature = "trials"))]
    let _ = rest;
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

pub struct Wires {
    from: Stdin,
    pub to: Stdout,
}

impl Wires {
    fn request(&mut self) -> Result<Request, Box<dyn Error>> {
        let bytes = wire::receive(&mut self.from, MAX_CART + MAX_CODE)?;
        Request::decode(&bytes).ok_or_else(|| "unknown request".into())
    }

    fn answer(&mut self, answer: &Answer) -> io::Result<()> {
        wire::send(&mut self.to, &answer.encode())
    }
}

/// Takes the translations that the window has, and gives it the others. The window stops listening to them when the code of the game may run.
fn open(wires: &mut Wires, cart: &[u8]) -> Result<Machine, Box<dyn Error>> {
    let opening = Opening::new(cart, true)?;
    let names = opening.names();
    let count = names.len();
    wires.answer(&Answer::Programs(names))?;
    let Request::Known { mut codes, keep } = wires.request()? else { return Err("the translations come second".into()) };
    codes.resize(count, None);
    let (mut modules, mut new) = (Vec::new(), Vec::new());
    for (index, code) in codes.into_iter().enumerate() {
        // SAFETY: the window keeps them under their names, whole, as a process like this one gave them before its game ran.
        let known = code.and_then(|code| unsafe { opening.known(&code) });
        let fresh = known.is_none();
        let module = known.map_or_else(|| opening.translate(index), Ok)?;
        new.push(if fresh && keep { Some(module.serialize()?) } else { None });
        modules.push(module);
    }
    if new.iter().flatten().map(Vec::len).sum::<usize>() > MAX_CODE {
        new.clear();
    }
    wires.answer(&Answer::Translated(new))?;
    let Request::Open = wires.request()? else { return Err("the opening comes third".into()) };
    opening.finish(modules)
}

fn read_card(files: &Files) -> card::Card {
    let text = files.get(card::CARD).and_then(|bytes| std::str::from_utf8(bytes).ok()).unwrap_or_default();
    card::parse(text).unwrap_or_else(|_| card::Card { players: 1, ..Default::default() })
}

/// Checks the cartridge too, without running it.
fn describe(cart: &[u8]) -> Result<Card, String> {
    prepare(cart, false)?;
    let mut files = resources(cart);
    let card::Card { title, author, players, .. } = read_card(&files);
    let made_with = files.remove(card::MADE_WITH).and_then(|bytes| String::from_utf8(bytes).ok()).unwrap_or_default();
    Ok(Card { title, author, players, made_with, cover: files.get(COVER).and_then(|file| cover::read(file)) })
}

/// Only the reports of the other host read these lists: they would grow for ever.
fn forget_reports(machine: &mut Machine) {
    let console = &mut machine.live.store.data_mut().console;
    console.sound.events = None;
    console.watched = None;
}

fn play(wires: &mut Wires, shared: &Shared, trial: &str) -> Result<(), Box<dyn Error>> {
    let cart = match wires.request()? {
        Request::Cart(cart) => cart,
        Request::Cover(file) => return Ok(wires.answer(&Answer::Card(Card { players: 1, cover: cover::read(&file), ..Default::default() }))?),
        Request::Card(cart) => return Ok(wires.answer(&Answer::Card(describe(&cart)?))?),
        _ => return Err("the cartridge comes first".into()),
    };
    let card = read_card(&resources(&cart));
    let mut machine = open(wires, &cart)?;
    forget_reports(&mut machine);
    wires.answer(&Answer::Ready { title: card.title, id: card.id, players: card.players })?;
    let Request::Start { save } = wires.request()? else { return Err("the save comes last".into()) };
    if let Some(save) = save {
        machine.live.store.data_mut().console.insert_save(&save);
    }
    machine.init()?;
    wires.answer(&Answer::Started)?;

    let mut rgba = vec![0; PICTURE_BYTES];
    let mut undrawn = false;
    loop {
        let (buttons, mouse, draw) = match wires.request()? {
            Request::Turn { buttons, mouse, draw } => (buttons, mouse, draw),
            Request::Save => {
                wires.answer(&Answer::State(machine.save()))?;
                continue;
            }
            Request::Load(state) => {
                let refused = machine.load(&state).err().map(|why| why.to_string());
                forget_reports(&mut machine);
                undrawn = true;
                wires.answer(&Answer::Loaded(refused))?;
                continue;
            }
            _ => return Err("only turns and states come now".into()),
        };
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
        #[cfg(feature = "trials")]
        super::trials::go_wrong(trial, turn.frame, wires);
        #[cfg(not(feature = "trials"))]
        let _ = trial;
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
        turn.waiting = console.waiting() > 0;
        turn.wants_mouse = console.wants_mouse();
        turn.save = console.new_save().map(<[u8]>::to_vec);
        wires.answer(&Answer::Turn(turn))?;
    }
}
