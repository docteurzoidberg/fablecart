//! Serves the web player and the game on this computer only.

use serde_json::{Value, json};
use std::{fs, io::{BufRead, BufReader, Write}, net::{TcpListener, TcpStream}, path::{Path, PathBuf}, time::Duration};

pub fn serve(cart: &Path, player: &Path, port: Option<&str>) -> Result<Value, String> {
    let wanted = port.map(|p| p.parse::<u16>().map_err(|_| "--port needs a number")).transpose()?;
    let ports = wanted.map_or(8650..=8669, |p| p..=p);
    let listener = ports.clone().find_map(|p| TcpListener::bind(("127.0.0.1", p)).ok());
    let listener = listener.ok_or_else(|| format!("ports {ports:?} are busy"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    println!("{:#}", json!({
        "ok": true,
        "url": format!("http://localhost:{port}/?cart=/game.wasm"),
        "note": "serving until stopped; after ./console build, reloading the page is enough",
    }));
    for stream in listener.incoming().flatten() {
        let (cart, player) = (cart.to_owned(), player.to_owned());
        std::thread::spawn(move || answer(stream, &cart, &player));
    }
    Ok(json!({ "ok": true }))
}

fn answer(mut stream: TcpStream, cart: &Path, player: &Path) -> Option<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut lines = BufReader::new(stream.try_clone().ok()?).lines().map_while(Result::ok);
    let request = lines.next()?;
    lines.take_while(|l| !l.is_empty()).for_each(drop);
    let path = request.split(' ').nth(1)?.split('?').next()?.to_owned();
    let (status, kind, body) = match file(&path, cart, player).and_then(|f| fs::read(&f).ok().map(|body| (f, body))) {
        Some((file, body)) => {
            let kind = match file.extension()?.to_str()? {
                "html" => "text/html",
                "js" => "text/javascript",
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
fn file(path: &str, cart: &Path, player: &Path) -> Option<PathBuf> {
    match path {
        "/game.wasm" => Some(cart.to_owned()),
        "/" => Some(player.join("web/index.html")),
        "/main.js" | "/worker.js" | "/console.js" | "/speaker.js" | "/speaker-worklet.js" => Some(player.join("web").join(&path[1..])),
        "/carts/console_core.wasm" => Some(player.join("target/wasm32-unknown-unknown/release/console_core.wasm")),
        _ => None,
    }
}
