//! Shows a game to the player: in its own window, or in the browser, where it is served on this computer only.

use crate::{install::Home, places::Places, site};
use serde_json::{Value, json};
use std::{collections::HashMap, fs, io::{BufRead, BufReader, ErrorKind, Read, Write}, net::{TcpListener, TcpStream}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Arc, Mutex}, time::Duration};

/// Where the games of the player are recorded.
const PLAYED: &str = "out/played";
const MAX_RECORDING: usize = 8 << 20;

/// Number of the file of each page that was opened.
type Recordings = Arc<Mutex<HashMap<String, u32>>>;

/// Says what is wrong with a file that cannot be a cartridge. The page checks the rest, and explains it there.
pub fn cartridge(file: &Path) -> Result<(), String> {
    let mut start = [0; 4];
    let read = fs::File::open(file).and_then(|mut f| f.read_exact(&mut start));
    match read {
        Err(error) if error.kind() != ErrorKind::UnexpectedEof => Err(format!("{}: {error}", file.display())),
        Ok(()) if start == *b"\0asm" => Ok(()),
        _ => Err(format!("{}: not a cartridge, expected a .wasm file such as those that fablecart build puts in dist/", file.display())),
    }
}

/// The code of the window when it cannot open: no screen, or a system library that is missing.
const NO_WINDOW: i32 = 3;

/// Plays in the window until the player closes it, or shows its menu without a cartridge. Nothing when this computer has none: the browser is then left.
/// `record` keeps what the player does, for the author of the game. `address` is another site than the usual one, for the menu.
pub fn window(cart: Option<&Path>, places: &Places, record: bool, address: Option<&str>) -> Option<Result<Value, Value>> {
    let mut command = Command::new(&places.window);
    command.args(cart).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Ok(home) = Home::find() {
        command.arg("--saves").arg(home.data().join("saves")).arg("--states").arg(home.data().join("states")).arg("--translated").arg(home.translated()).arg("--played").arg(home.data().join("played.txt")).arg("--options").arg(home.data().join("options.txt"));
        // Only the menu shows the site.
        if cart.is_none() {
            command.arg("--site").arg(address.unwrap_or(site::SITE)).arg("--online").arg(home.data().join("online"));
        }
    }
    if record {
        command.args(["--record", PLAYED]);
    }
    let output = command.output().ok().filter(|output| output.status.code() != Some(NO_WINDOW))?;
    let said = String::from_utf8_lossy(&output.stdout);
    let all = |start: &str| said.lines().filter_map(|line| line.strip_prefix(start)).map(str::to_owned).collect::<Vec<_>>();
    let (stopped, recorded) = (all("stopped: "), all("recorded: "));
    let mut answer = json!({ "ok": output.status.success() && stopped.is_empty(), "note": "the player closed the window" });
    if !recorded.is_empty() {
        answer["recordings"] = json!(recorded);
    }
    if !stopped.is_empty() {
        answer["step"] = json!("play");
        answer["error"] = json!(format!("the game stopped: {}", stopped.join("; then: ")));
    } else if !output.status.success() {
        answer["step"] = json!("play");
        answer["error"] = json!(String::from_utf8_lossy(&output.stderr).trim());
    }
    Some(if answer["ok"] == true { Ok(answer) } else { Err(answer) })
}

/// Translates the engine of the games in TypeScript for this processor, so that nobody waits for it at the first game.
/// Says whether it was done: without a window, or when it fails, the first game does it.
pub fn prepare(places: &Places, home: &Home) -> bool {
    let entries = fs::read_dir(&places.libraries).into_iter().flatten().flatten().map(|e| e.path());
    let mut libraries: Vec<PathBuf> = entries.filter(|p| p.extension().is_some_and(|e| e == "wasm")).collect();
    libraries.sort();
    let output = Command::new(&places.window).arg("--prepare").arg(home.translated()).arg(&places.runtime).args(libraries).output();
    output.is_ok_and(|output| output.status.success())
}

/// The same in a page of the browser.
pub fn serve(cart: &Path, places: Places, port: Option<&str>, load: bool, record: bool) -> Result<Value, String> {
    let wanted = port.map(|p| p.parse::<u16>().map_err(|_| "--port needs a number")).transpose()?;
    let ports = wanted.map_or(8650..=8669, |p| p..=p);
    let listener = ports.clone().find_map(|p| TcpListener::bind(("127.0.0.1", p)).ok());
    let listener = listener.ok_or_else(|| format!("ports {ports:?} are busy"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let options = [(record, "&record=1"), (load, "&load=1")].map(|(wanted, text)| if wanted { text } else { "" }).concat();
    let mut hello = json!({ "ok": true, "url": format!("http://localhost:{port}/?cart=/game.wasm{options}"), "note": "serving until stopped" });
    if record {
        hello["recordings"] = json!(format!("{PLAYED}/N.inputs, one per game of the player, the last number is the latest"));
        hello["note"] = json!("serving until stopped; after fablecart run or build, reloading the page is enough");
    }
    // In one write: whoever waits for the address must not read half of the answer.
    let hello = format!("{hello:#}\n");
    std::io::stdout().write_all(hello.as_bytes()).map_err(|e| e.to_string())?;
    let (recordings, places) = (Recordings::default(), Arc::new(places));
    for stream in listener.incoming().flatten() {
        let (cart, places, recordings) = (cart.to_owned(), places.clone(), recordings.clone());
        std::thread::spawn(move || answer(stream, &cart, &places, port, record.then_some(&recordings)));
    }
    Ok(json!({ "ok": true }))
}

/// Keeps the buttons of a player, sent by the page. Only our own page may write here.
fn record(query: &str, headers: &[String], port: u16, body: &mut impl Read, recordings: &Recordings) -> Option<()> {
    let header = |name: &str| headers.iter().filter_map(|h| h.split_once(':')).find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim());
    let ours = [format!("http://localhost:{port}"), format!("http://127.0.0.1:{port}")];
    let length = header("content-length")?.parse::<usize>().ok().filter(|l| *l <= MAX_RECORDING)?;
    let page = query.strip_prefix("page=").filter(|id| !id.is_empty() && id.len() <= 40)?;
    if !ours.iter().any(|o| header("origin") == Some(o)) {
        return None;
    }
    let mut text = vec![0; length];
    body.read_exact(&mut text).ok()?;
    if !text.iter().all(|b| *b == b'\n' || (b' '..=b'~').contains(b)) {
        return None;
    }
    let mut known = recordings.lock().ok()?;
    let number = known.get(page).copied().unwrap_or_else(|| {
        let numbers = fs::read_dir(PLAYED).into_iter().flatten().flatten().filter_map(|f| f.path().file_stem()?.to_str()?.parse::<u32>().ok());
        numbers.max().unwrap_or(0) + 1
    });
    fs::create_dir_all(PLAYED).ok()?;
    let header = format!("# Replay with: fablecart run --inputs {PLAYED}/{number}.inputs --frames ");
    fs::write(format!("{PLAYED}/{number}.inputs"), [header.as_bytes(), &text].concat()).ok()?;
    known.insert(page.to_owned(), number);
    Some(())
}

fn answer(mut stream: TcpStream, cart: &Path, places: &Places, port: u16, recordings: Option<&Recordings>) -> Option<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut lines = reader.by_ref().lines().map_while(Result::ok);
    let request = lines.next()?;
    let headers: Vec<String> = lines.take_while(|l| !l.is_empty()).collect();
    if let Some(query) = request.strip_prefix("POST /played?").and_then(|r| r.split(' ').next()) {
        let status = if recordings.and_then(|r| record(query, &headers, port, &mut reader, r)).is_some() { "204 No Content" } else { "400 Bad Request" };
        return write!(stream, "HTTP/1.1 {status}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").ok();
    }
    let path = request.split(' ').nth(1)?.split('?').next()?.to_owned();
    let (status, kind, body) = match file(&path, cart, places).and_then(|f| fs::read(&f).ok().map(|body| (f, body))) {
        Some((file, body)) => {
            let kind = match file.extension()?.to_str()? {
                "html" => "text/html",
                "js" => "text/javascript",
                "css" => "text/css",
                "wasm" => "application/wasm",
                _ => "text/plain",
            };
            ("200 OK", kind, body)
        }
        None => ("404 Not Found", "text/plain", b"not found".to_vec()),
    };
    write!(stream, "HTTP/1.1 {status}\r\ncontent-type: {kind}\r\ncontent-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n", body.len()).ok()?;
    stream.write_all(&body).ok()
}

/// Only these files are served: a request never becomes a path.
fn file(path: &str, cart: &Path, places: &Places) -> Option<PathBuf> {
    match path {
        "/game.wasm" => Some(cart.to_owned()),
        "/" => Some(places.page.join("index.html")),
        "/main.js" | "/worker.js" | "/console.js" | "/speaker.js" | "/recorder.js" | "/gamepads.js" | "/mouse.js" | "/pace.js" | "/whole-screen.js" | "/speaker-worklet.js" | "/pause.js"
        | "/texts.js" | "/start.js" | "/page.css" => Some(places.page.join(&path[1..])),
        "/carts/console_core.wasm" => Some(places.core.clone()),
        _ => None,
    }
}
