//! What the console asks on the network, the same on every system, without any other program: its new versions, and the games of the site.

mod refusal;

use std::{io::Read, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};
use ureq::{Agent, http::Response, tls::{RootCerts, TlsConfig}};

/// To find the other side: somebody waits in front of the menu.
const FINDING: Duration = Duration::from_secs(10);
/// Without a word for this long, the other side is said not to answer.
const SILENCE: Duration = Duration::from_secs(20);
/// The site checks a game before it answers.
const WORK: Duration = Duration::from_secs(120);
/// For one answer, even when it comes slowly.
const LONGEST: Duration = Duration::from_secs(900);
/// An answer in words, or the explanation of a refusal.
const MAX_WORDS: u64 = 1 << 20;

/// Why nothing came.
#[derive(Debug, PartialEq)]
pub enum Failure {
    /// The other side answered with this code.
    Code(u16),
    /// No answer, or half of one, with the reason for the one who looks for it.
    Silent(String),
    /// Nobody waits for it any more.
    Stopped,
    TooLong,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Code(code) => write!(f, "the answer has the code {code}"),
            Self::Silent(why) => f.write_str(why),
            Self::Stopped => f.write_str("stopped"),
            Self::TooLong => f.write_str("the answer is too long"),
        }
    }
}

/// The address of a site, without its last `/`. In clear, only this computer can be asked, for a trial: elsewhere, somebody on the way could read a key or change a game.
pub fn site(given: &str) -> Result<String, String> {
    let site = given.trim_end_matches('/');
    let plain = |host: &str| host.starts_with(|c: char| c.is_ascii_alphanumeric()) && host.bytes().all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b));
    let here = |host: &str| ["localhost", "127.0.0.1"].contains(&host.split(':').next().unwrap_or_default());
    let right = match site.split_once("://") {
        Some(("https", host)) => plain(host),
        Some(("http", host)) => plain(host) && here(host),
        _ => false,
    };
    if right { Ok(site.into()) } else { Err(format!("{given} is not the address of a site: https://NAME, or http://localhost:PORT for a trial")) }
}

#[derive(Clone)]
pub struct Web(Agent);

impl Web {
    /// `address` tells whether everything must stay encrypted. `moves` is how many times an answer may send elsewhere: never for a site that receives a key, whose
    /// redirection is then an answer like another one.
    pub fn new(address: &str, moves: u32) -> Self {
        let roots = if cfg!(target_os = "macos") { RootCerts::WebPki } else { RootCerts::PlatformVerifier };
        // Said to be old because it lacks what would resist a quantum computer. What travels here is public, except a key that its player can change. The other choice
        // needs more tools to compile for every system.
        #[allow(deprecated)]
        let secrets = rustls::crypto::ring::default_provider();
        let tls = TlsConfig::builder().root_certs(roots).unversioned_rustls_crypto_provider(Arc::new(secrets)).build();
        let config = Agent::config_builder().https_only(address.starts_with("https:")).max_redirects(moves).max_redirects_will_error(moves > 0).http_status_as_error(false).tls_config(tls).user_agent("fablecart")
            .timeout_resolve(Some(FINDING)).timeout_connect(Some(FINDING)).timeout_recv_response(Some(WORK)).timeout_per_read(Some(SILENCE)).timeout_global(Some(LONGEST));
        Self(refusal::agent(config.build()))
    }

    /// The whole file, or nothing. `progress` receives the bytes that came.
    pub fn get(&self, url: &str, limit: u64, stop: &AtomicBool, progress: impl Fn(u64)) -> Result<Vec<u8>, Failure> {
        let request = self.0.get(url).config().timeout_recv_response(Some(SILENCE)).build();
        let answer = request.call().map_err(silent)?;
        match answer.status().as_u16() {
            200 => read(answer, limit, stop, progress),
            code => Err(Failure::Code(code)),
        }
    }

    /// Asks with a key, and sends `file` when there is one. The code of the answer, and its words.
    pub fn ask(&self, url: &str, key: &str, file: Option<&[u8]>) -> Result<(u16, Vec<u8>), Failure> {
        let key = format!("Bearer {key}");
        let answer = match file {
            Some(file) => self.0.post(url).header("Authorization", key).header("Content-Type", "application/wasm").send(file),
            None => self.0.get(url).header("Authorization", key).call(),
        };
        let answer = answer.map_err(silent)?;
        let code = answer.status().as_u16();
        Ok((code, read(answer, MAX_WORDS, &AtomicBool::new(false), |_| {})?))
    }
}

fn silent(error: ureq::Error) -> Failure {
    Failure::Silent(error.to_string())
}

fn read(answer: Response<ureq::Body>, limit: u64, stop: &AtomicBool, progress: impl Fn(u64)) -> Result<Vec<u8>, Failure> {
    // Counted here: the library then has nothing to refuse.
    let mut body = answer.into_body().into_with_config().limit(u64::MAX).reader();
    let (mut bytes, mut part) = (Vec::new(), [0; 16384]);
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(Failure::Stopped);
        }
        match body.read(&mut part) {
            Ok(0) => return Ok(bytes),
            Ok(count) => bytes.extend(&part[..count]),
            Err(error) => return Err(Failure::Silent(error.to_string())),
        }
        if bytes.len() as u64 > limit {
            return Err(Failure::TooLong);
        }
        progress(bytes.len() as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{BufRead, BufReader, Write}, net::{Shutdown, TcpListener}};

    /// Answers with these bytes, whatever is asked, and gives back what it was asked.
    fn once(answer: &'static [u8]) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let asked = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let lines: Vec<String> = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|line| !line.is_empty()).collect();
            let _ = stream.write_all(answer);
            // As real servers do: to close at once, with a file still on its way, loses the answer now and then, before any program can read it (10 times in 4000
            // on Linux, measured without our code).
            let _ = stream.shutdown(Shutdown::Write);
            std::thread::sleep(Duration::from_millis(20));
            lines.join("\n")
        });
        (address, asked)
    }

    const GO: AtomicBool = AtomicBool::new(false);

    #[test]
    fn only_a_safe_address_is_a_site() {
        for right in ["https://games.example.org", "http://localhost:3000/", "http://127.0.0.1:80"] {
            assert_eq!(site(right).unwrap(), right.trim_end_matches('/'));
        }
        for wrong in ["http://games.example.org", "https://a@b.org", "http://localhost.example.org", "http://localhost@b.org", "https://", "https://..", "ftp://localhost", "localhost:3000", "https://a.org/x?y"] {
            assert!(site(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn half_of_a_file_is_nothing() {
        let get = |answer, limit| {
            let (address, _) = once(answer);
            Web::new(&address, 0).get(&address, limit, &GO, |_| {})
        };
        assert_eq!(get(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\ngame", 4).unwrap(), b"game");
        assert!(matches!(get(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\ngame", 9), Err(Failure::Silent(_))));
        assert_eq!(get(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\ngame", 3), Err(Failure::TooLong));
        assert_eq!(get(b"HTTP/1.1 410 Gone\r\nContent-Length: 0\r\n\r\n", 9), Err(Failure::Code(410)));
        assert!(matches!(get(b"", 9), Err(Failure::Silent(_))));
    }

    #[test]
    fn a_key_never_follows_a_redirection() {
        let (elsewhere, asked) = once(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
        let answer: &'static str = Box::leak(format!("HTTP/1.1 302 Found\r\nLocation: {elsewhere}/x\r\nContent-Length: 0\r\n\r\n").into_boxed_str());
        let (address, first) = once(answer.as_bytes());
        assert_eq!(Web::new(&address, 0).ask(&address, "KEY", None).unwrap().0, 302);
        assert!(first.join().unwrap().contains("Bearer KEY"));
        assert!(!asked.is_finished());
        // A new version of the console is sent from another address.
        let (address, _) = once(answer.as_bytes());
        assert_eq!(Web::new(&address, 5).get(&address, 9, &GO, |_| {}), Ok(Vec::new()));
    }

    /// A site that refuses a file before it has all of it: its explanation must still arrive.
    #[test]
    fn a_refusal_before_the_end_of_the_file_is_read() {
        for _ in 0..20 {
            let (address, _) = once(b"HTTP/1.1 413 Too Large\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}");
            assert_eq!(Web::new(&address, 0).ask(&address, "KEY", Some(&vec![0; 8 << 20])), Ok((413, b"{}".to_vec())));
        }
    }

    #[test]
    fn what_must_be_encrypted_stays_so() {
        let web = Web::new("https://games.example.org", 5);
        assert!(matches!(web.get("http://127.0.0.1:9/", 9, &GO, |_| {}), Err(Failure::Silent(_))));
    }
}
