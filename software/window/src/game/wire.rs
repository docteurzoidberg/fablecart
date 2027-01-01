//! What the window and the game process say to each other. The window never trusts an answer: every size has a limit, and texts
//! lose their control characters.

use console_core::{BLOCK, Devices, HEIGHT, MAX_SAVE, MouseInput, WIDTH, player, shell::{COVER_COLORS, COVER_HEIGHT, COVER_WIDTH, Cover}};
use native::machine::Name;
use std::io::{self, Read, Write};

pub const PICTURE_BYTES: usize = WIDTH * HEIGHT * 4;
pub const SOUND_BYTES: usize = BLOCK * 4;
/// The memory that both processes see: the picture, then the sound of the turn.
pub const SHARED_BYTES: usize = PICTURE_BYTES + SOUND_BYTES;
/// A game file is never larger than this.
pub const MAX_CART: usize = 64 << 20;
/// The programs of a game, translated. Longer ones are translated again each time.
pub const MAX_CODE: usize = 128 << 20;
/// Far more libraries than there are.
const MAX_MODULES: u64 = 64;
/// More than the largest memory of a game and the largest console.
pub const MAX_STATE: usize = 96 << 20;
const MAX_TEXT: usize = 2000;
const COVER_PIXELS: usize = COVER_WIDTH * COVER_HEIGHT;
pub const MAX_ANSWER: usize = MAX_SAVE + COVER_PIXELS + 4 * MAX_TEXT + 4096;

/// What the window asks. The first four come once, in this order; `Card` and `Cover` come alone.
pub enum Request {
    Cart(Vec<u8>),
    /// For each program of `Answer::Programs`, its translation when the window has one. `keep`: the window wants the others.
    Known { codes: Vec<Option<Vec<u8>>>, keep: bool },
    /// The code of the game may run from here: nothing that the process gives is kept for another game any more.
    Open,
    /// `languages` are those that the player reads.
    Start { save: Option<Vec<u8>>, languages: String, devices: Devices, seed: u32 },
    Turn { buttons: u64, mouse: MouseInput, devices: Devices, draw: bool },
    /// What the list of the games shows of this cartridge. The game does not run.
    Card(Vec<u8>),
    /// A picture alone, from the site. It comes alone too, and its answer is a card with nothing else.
    Cover(Vec<u8>),
    /// Between two turns: everything needed to go on from here.
    Save,
    /// Goes on from this state.
    Load(Vec<u8>),
}

#[derive(Debug, PartialEq)]
pub enum Answer {
    /// The names of the programs in the cartridge.
    Programs(Vec<Name>),
    /// For each program, its translation when it is new.
    Translated(Vec<Option<Vec<u8>>>),
    Ready { title: String, id: String, players: u32 },
    /// The language that the game was given.
    Started(String),
    Turn(Turn),
    Card(Card),
    State(Vec<u8>),
    /// Why the state is refused, or nothing when it is loaded. The game goes on in both cases.
    Loaded(Option<String>),
    /// The game stopped, and why.
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub title: String,
    pub author: String,
    pub players: u32,
    /// What the cartridge says of the console that made it.
    pub made_with: String,
    pub cover: Option<Cover>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Turn {
    /// Frames computed since the beginning.
    pub frame: u32,
    /// The game computed a frame, or waited because of the work that it owes.
    pub computed: bool,
    /// The next turn will not compute a frame either: what the player does is kept for later.
    pub waiting: bool,
    /// The picture in the shared memory is new.
    pub drawn: bool,
    /// The game asks to hold the mouse.
    pub wants_mouse: bool,
    pub computing_ns: u64,
    pub drawing_ns: u64,
    pub save: Option<Vec<u8>>,
}

/// Writes numbers and blocks one after the other.
#[derive(Default)]
struct Writer(Vec<u8>);

impl Writer {
    fn number(&mut self, value: u64) -> &mut Self {
        self.0.extend(value.to_le_bytes());
        self
    }

    fn block(&mut self, bytes: &[u8]) -> &mut Self {
        self.number(bytes.len() as u64).0.extend(bytes);
        self
    }

    fn codes(&mut self, codes: &[Option<Vec<u8>>]) -> &mut Self {
        codes.iter().fold(self.number(codes.len() as u64), |out, code| out.optional(code.as_deref()))
    }

    fn optional(&mut self, bytes: Option<&[u8]>) -> &mut Self {
        match bytes {
            Some(bytes) => self.number(1).block(bytes),
            None => self.number(0),
        }
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn number(&mut self) -> Option<u64> {
        let (value, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(u64::from_le_bytes(*value))
    }

    fn block(&mut self, most: usize) -> Option<&'a [u8]> {
        let size = usize::try_from(self.number()?).ok().filter(|size| *size <= most)?;
        let (block, rest) = self.0.split_at_checked(size)?;
        self.0 = rest;
        Some(block)
    }

    fn optional(&mut self, most: usize) -> Option<Option<&'a [u8]>> {
        if self.number()? == 0 { Some(None) } else { self.block(most).map(Some) }
    }

    /// A text that can be shown anywhere, a terminal included.
    fn text(&mut self) -> Option<String> {
        Some(String::from_utf8_lossy(self.block(MAX_TEXT)?).chars().map(|c| if c.is_control() { ' ' } else { c }).collect())
    }

    fn many<T>(&mut self, mut one: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let count = self.number().filter(|count| *count <= MAX_MODULES)?;
        (0..count).map(|_| one(self)).collect()
    }

    fn codes(&mut self) -> Option<Vec<Option<Vec<u8>>>> {
        self.many(|from| Some(from.optional(MAX_CODE)?.map(<[u8]>::to_vec)))
    }

    fn cover(&mut self) -> Option<Cover> {
        let count = self.number().filter(|count| *count <= COVER_COLORS as u64)?;
        let colors = (0..count).map(|_| self.number().map(|rgb| rgb as u32 & 0xff_ffff)).collect::<Option<_>>()?;
        Some(Cover { colors, pixels: self.block(COVER_PIXELS)?.to_vec() }).filter(Cover::is_whole)
    }

    fn end<T>(self, value: T) -> Option<T> {
        self.0.is_empty().then_some(value)
    }
}

/// The beginning of a text, cut between two characters.
fn short(text: &str) -> &[u8] {
    &text.as_bytes()[..text.floor_char_boundary(MAX_TEXT)]
}

impl Request {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::default();
        match self {
            Self::Cart(bytes) => out.number(0).block(bytes),
            Self::Start { save, languages, devices, seed } => out.number(1).optional(save.as_deref()).block(short(languages)).number(player::pack(*devices).into()).number((*seed).into()),
            Self::Turn { buttons, mouse, devices, draw } => {
                let (x, y) = mouse.position.unwrap_or_default();
                out.number(2).number(*buttons).number(player::pack(*devices).into()).number(u64::from(*draw)).number(u64::from(mouse.position.is_some())).number(u64::from(mouse.available));
                [x, y, mouse.motion.0, mouse.motion.1].iter().fold(&mut out, |out, n| out.number(*n as u32 as u64))
            }
            Self::Known { codes, keep } => out.number(3).number(u64::from(*keep)).codes(codes),
            Self::Open => out.number(4),
            Self::Card(bytes) => out.number(5).block(bytes),
            Self::Save => out.number(6),
            Self::Load(state) => out.number(7).block(state),
            Self::Cover(file) => out.number(8).block(file),
        };
        out.0
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut from = Reader(bytes);
        let request = match from.number()? {
            0 => Self::Cart(from.block(MAX_CART)?.to_vec()),
            1 => Self::Start { save: from.optional(MAX_SAVE)?.map(<[u8]>::to_vec), languages: from.text()?, devices: player::unpack(from.number()? as u32), seed: from.number()? as u32 },
            2 => {
                let (buttons, devices, draw, placed, available) = (from.number()?, player::unpack(from.number()? as u32), from.number()? != 0, from.number()? != 0, from.number()? != 0);
                let mut next = || from.number().map(|n| n as u32 as i32);
                let (place, motion) = ((next()?, next()?), (next()?, next()?));
                Self::Turn { buttons, devices, draw, mouse: MouseInput { position: placed.then_some(place), motion, available } }
            }
            3 => {
                let keep = from.number()? != 0;
                Self::Known { codes: from.codes()?, keep }
            }
            4 => Self::Open,
            5 => Self::Card(from.block(MAX_CART)?.to_vec()),
            6 => Self::Save,
            7 => Self::Load(from.block(MAX_STATE)?.to_vec()),
            8 => Self::Cover(from.block(MAX_CART)?.to_vec()),
            _ => return None,
        };
        from.end(request)
    }
}

impl Answer {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::default();
        match self {
            Self::Ready { title, id, players } => out.number(0).block(short(title)).block(short(id)).number(u64::from(*players)),
            Self::Started(language) => out.number(1).block(short(language)),
            Self::Turn(turn) => out.number(2).number(u64::from(turn.frame)).number(u64::from(turn.computed)).number(u64::from(turn.waiting)).number(u64::from(turn.drawn))
                .number(u64::from(turn.wants_mouse)).number(turn.computing_ns).number(turn.drawing_ns).optional(turn.save.as_deref()),
            Self::Failed(why) => out.number(3).block(short(why)),
            Self::Programs(names) => names.iter().fold(out.number(4).number(names.len() as u64), |out, name| out.block(name)),
            Self::Translated(codes) => out.number(5).codes(codes),
            Self::State(state) => out.number(7).block(state),
            Self::Loaded(None) => out.number(8).number(0),
            Self::Loaded(Some(why)) => out.number(8).number(1).block(short(why)),
            Self::Card(card) => {
                out.number(6).block(short(&card.title)).block(short(&card.author)).number(u64::from(card.players)).block(short(&card.made_with));
                let Some(cover) = &card.cover else { return out.number(0).0.clone() };
                cover.colors.iter().fold(out.number(1).number(cover.colors.len() as u64), |out, color| out.number(u64::from(*color))).block(&cover.pixels)
            }
        };
        out.0
    }

    /// Nothing for an answer that the game process should never give.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut from = Reader(bytes);
        let answer = match from.number()? {
            0 => Self::Ready { title: from.text()?, id: from.text()?, players: from.number()?.clamp(1, 4) as u32 },
            1 => Self::Started(from.text()?),
            2 => Self::Turn(Turn {
                frame: u32::try_from(from.number()?).ok()?,
                computed: from.number()? != 0,
                waiting: from.number()? != 0,
                drawn: from.number()? != 0,
                wants_mouse: from.number()? != 0,
                computing_ns: from.number()?,
                drawing_ns: from.number()?,
                save: from.optional(MAX_SAVE)?.map(<[u8]>::to_vec),
            }),
            3 => Self::Failed(from.text()?),
            4 => Self::Programs(from.many(|from| from.block(size_of::<Name>())?.try_into().ok())?),
            5 => Self::Translated(from.codes()?),
            7 => Self::State(from.block(MAX_STATE)?.to_vec()),
            8 => Self::Loaded(if from.number()? == 0 { None } else { Some(from.text()?) }),
            6 => Self::Card(Card {
                title: from.text()?,
                author: from.text()?,
                players: from.number()?.clamp(1, 4) as u32,
                made_with: from.text()?,
                cover: if from.number()? == 0 { None } else { Some(from.cover()?) },
            }),
            _ => return None,
        };
        from.end(answer)
    }
}

/// A message is its size on 4 bytes, then its content.
pub fn send(to: &mut impl Write, content: &[u8]) -> io::Result<()> {
    // One write for a small message: the other side then wakes up once.
    let mut out = Vec::with_capacity(content.len() + 4);
    out.extend((content.len() as u32).to_le_bytes());
    out.extend(content);
    to.write_all(&out)?;
    to.flush()
}

pub fn receive(from: &mut impl Read, most: usize) -> io::Result<Vec<u8>> {
    let mut size = [0; 4];
    from.read_exact(&mut size)?;
    let size = u32::from_le_bytes(size) as usize;
    if size > most {
        return Err(io::Error::other("message too long"));
    }
    let mut content = vec![0; size];
    from.read_exact(&mut content)?;
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_come_back_the_same() {
        for answer in [
            Answer::Ready { title: "Été".into(), id: "ab".into(), players: 2 },
            Answer::Started("pt-BR".into()),
            Answer::Turn(Turn { frame: 7, computed: true, waiting: true, drawn: true, wants_mouse: true, computing_ns: 5, drawing_ns: 6, save: Some(vec![1, 2]) }),
            Answer::Failed("stopped".into()),
            Answer::Programs(vec![[1; 32], [2; 32]]),
            Answer::Translated(vec![None, Some(vec![1, 2, 3])]),
            Answer::State(vec![4, 5]),
            Answer::Loaded(None),
            Answer::Loaded(Some("another cartridge".into())),
            Answer::Card(Card { title: "Été".into(), author: "Me".into(), players: 1, made_with: "0.1.0".into(), cover: None }),
        ] {
            let bytes = answer.encode();
            assert_eq!(Answer::decode(&bytes), Some(answer));
            // Cut anywhere, or longer: refused.
            assert!((0..bytes.len()).all(|end| Answer::decode(&bytes[..end]).is_none()));
            assert_eq!(Answer::decode(&[&bytes[..], &[0]].concat()), None);
        }
    }

    #[test]
    fn a_hostile_answer_is_refused_or_made_harmless() {
        assert_eq!(Answer::decode(&Answer::Failed("a\u{1b}[2Jb".into()).encode()), Some(Answer::Failed("a [2Jb".into())));
        let huge = Writer::default().number(3).number(u64::MAX).0.clone();
        assert_eq!(Answer::decode(&huge), None);
        assert_eq!(Answer::decode(&Writer::default().number(4).number(u64::MAX).0.clone()), None);
        let save = Turn { save: Some(vec![0; MAX_SAVE + 1]), ..Default::default() };
        assert_eq!(Answer::decode(&Answer::Turn(save).encode()), None);
        assert!(receive(&mut &u32::MAX.to_le_bytes()[..], MAX_ANSWER).is_err());
        let card = |colors: usize, pixels: usize, pixel: u8| Answer::Card(Card { players: 1, cover: Some(Cover { colors: vec![0; colors], pixels: vec![pixel; pixels] }), ..Default::default() });
        let whole = card(COVER_COLORS, COVER_PIXELS, COVER_COLORS as u8 - 1);
        assert_eq!(Answer::decode(&whole.encode()), Some(whole));
        for wrong in [card(COVER_COLORS + 1, COVER_PIXELS, 0), card(2, COVER_PIXELS - 1, 0), card(2, COVER_PIXELS, 2)] {
            assert_eq!(Answer::decode(&wrong.encode()), None);
        }
        let long = "é".repeat(MAX_TEXT);
        assert!(matches!(Answer::decode(&Answer::Failed(long).encode()), Some(Answer::Failed(text)) if text.len() == MAX_TEXT));
    }

    #[test]
    fn requests_come_back_the_same() {
        let mouse = MouseInput { position: Some((-1, 5)), motion: (3, -4), available: true };
        let devices = [console_core::Device::Xbox; 4];
        match Request::decode(&Request::Turn { buttons: 9, mouse, devices, draw: true }.encode()) {
            Some(Request::Turn { buttons: 9, mouse: again, devices: held, draw: true }) => assert_eq!((again, held), (mouse, devices)),
            _ => panic!("another request"),
        }
    }
}
