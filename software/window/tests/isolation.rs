//! The walls around the game, and the window when its process breaks. Without a screen and without a sound: SDL has drivers for that.
//! Needs the small games of `software/tests/build.sh`.

use sha2::{Digest, Sha256};
use std::{env, fs, io::{BufRead, BufReader, Write}, net::TcpListener, path::{Path, PathBuf}, process::{Command, Output}, time::Instant};

const WINDOW: &str = env!("CARGO_BIN_EXE_fablecart-window");

fn cart(name: &str) -> PathBuf {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../build/carts").join(name);
    assert!(file.exists(), "{}: run software/tests/build.sh first", file.display());
    file
}

fn folder(name: &str) -> PathBuf {
    let folder = env::temp_dir().join(format!("fablecart-{name}-{}", std::process::id()));
    fs::create_dir(&folder).unwrap();
    folder
}

fn window(cart: &Path, arguments: &[&str]) -> Output {
    Command::new(WINDOW).arg(cart).args(arguments).env("SDL_VIDEO_DRIVER", "dummy").env("SDL_AUDIO_DRIVER", "dummy").output().unwrap()
}

/// The same attempts without and with the walls. Without them they must all work, or they would prove nothing.
#[test]
fn a_game_that_escapes_reaches_nothing() {
    let folder = folder("probe");
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let output = Command::new(WINDOW).arg("--probe").arg(&folder).arg(&port).output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    let mut parts = text.split("closed in: ").skip(1);
    for expected in ["DONE", "refused"] {
        let results: Vec<&str> = parts.next().unwrap_or_default().lines().skip(1).collect();
        assert!(results.len() >= 12 && results.iter().all(|line| line.starts_with(expected)), "{expected}: {} {text}", results.len());
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_window_survives_its_game_process() {
    for (trial, expected) in [("crash", "the game process stopped"), ("garbage", "a wrong answer"), ("endless", "a wrong answer"), ("half", "does not answer"), ("hang", "does not answer")] {
        let begin = Instant::now();
        let output = window(&cart("planes.wasm"), &["--trial", trial, "--frames", "120"]);
        let said = String::from_utf8_lossy(&output.stdout).into_owned();
        assert!(said.starts_with("stopped: ") && said.contains(expected), "{trial}: {said} {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(output.status.code(), Some(1), "{trial}");
        assert!(begin.elapsed().as_secs() < 20, "{trial}: {:?}", begin.elapsed());
    }
}

/// Nobody is there: the window receives keys at given times.
#[test]
fn the_player_goes_from_the_menu_to_a_game_and_back() {
    const A: i32 = 27;
    const ESCAPE: i32 = 41;
    const UP: i32 = 82;
    const DOWN: i32 = 81;
    const NONE: i32 = 0;
    const RIGHT: i32 = 79;
    let folder = folder("menu");
    fs::copy(cart("duel.wasm"), folder.join("duel.wasm")).unwrap();
    // Skips the start, opens the list and plays. Stops the game, saves its state in the first place, loads it, and goes back to the list.
    // Plays again, leaves, goes back to the first screen and quits.
    // A game where nothing was pressed is not recorded.
    let keys = [A, A, A, RIGHT, ESCAPE, DOWN, A, A, DOWN, A, A, NONE, ESCAPE, UP, A, A, RIGHT, ESCAPE, UP, A, ESCAPE, UP, A].map(|key: i32| key.to_string()).join(",");
    let played = folder.join("data/played.txt");
    let mut window = Command::new(WINDOW).current_dir(&folder).arg("--type").arg(keys).arg("--states").arg(folder.join("states")).arg("--record").arg(folder.join("record")).arg("--played").arg(&played)
        .env("SDL_VIDEO_DRIVER", "dummy").env("SDL_AUDIO_DRIVER", "dummy").spawn().unwrap();
    let begin = Instant::now();
    let status = loop {
        if let Some(status) = window.try_wait().unwrap() {
            break Some(status);
        }
        if begin.elapsed().as_secs() > 90 {
            window.kill().unwrap();
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let games = fs::read_dir(folder.join("record")).map_or(0, |files| files.count());
    let state = |name: &str| fs::read_dir(folder.join("states")).ok().and_then(|mut games| games.next()?.ok()).is_some_and(|game| game.path().join(name).is_file());
    let states = [state("1.state"), state("auto.state"), state("2.state")];
    let dates = fs::read_to_string(&played).unwrap_or_default();
    fs::remove_dir_all(&folder).unwrap();
    assert!(status.is_some_and(|status| status.success()), "{status:?}");
    assert_eq!(games, 2);
    assert_eq!(states, [true, true, false]);
    assert!(dates.trim_end().ends_with("duel.wasm") && dates.lines().count() == 1, "{dates}");
}

/// The whole way of a game of the site: its list, its download, the game, then the same game without the site.
#[test]
fn the_player_plays_a_game_of_the_site() {
    const A: i32 = 27;
    const B: i32 = 6;
    const ESCAPE: i32 = 41;
    const UP: i32 = 82;
    const DOWN: i32 = 81;
    const RIGHT: i32 = 79;
    const NONE: i32 = 0;
    let folder = folder("online");
    let game = fs::read(cart("duel.wasm")).unwrap();
    let sha256: String = Sha256::digest(&game).iter().map(|byte| format!("{byte:02x}")).collect();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let site = format!("http://localhost:{}", listener.local_addr().unwrap().port());
    let list = format!(r#"{{"pages":1,"games":[{{"id":"duel","title":"Duel","player":"nora","players":2,"sha256":"{sha256}","size":{},"game":"{site}/duel.wasm","cover":"{site}/cover.png"}}]}}"#, game.len());
    std::thread::spawn(move || {
        // The list, the cover and the game: then the site is gone.
        for mut stream in listener.incoming().flatten().take(3) {
            let first = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|line| !line.is_empty()).collect::<Vec<_>>().swap_remove(0);
            let body = if first.contains("/duel.wasm") { game.clone() } else if first.contains("/api/v1/games") { list.clone().into_bytes() } else { b"not a picture".to_vec() };
            let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
            let _ = stream.write_all(&body);
        }
    });
    // Skips the start, opens ONLINE, takes the game and plays. Leaves it, goes back to the first screen, plays it again from OPEN, and quits.
    let keys = [A, DOWN, A, NONE, NONE, A, NONE, RIGHT, ESCAPE, UP, A, B, UP, A, A, NONE, RIGHT, ESCAPE, UP, A, B, UP, A].map(|key: i32| key.to_string()).join(",");
    let mut window = Command::new(WINDOW).current_dir(&folder).args(["--type", &keys, "--site", &site, "--online"]).arg(folder.join("online")).arg("--record").arg(folder.join("record"))
        .env("SDL_VIDEO_DRIVER", "dummy").env("SDL_AUDIO_DRIVER", "dummy").spawn().unwrap();
    let begin = Instant::now();
    let mut status = None;
    while status.is_none() && begin.elapsed().as_secs() < 90 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        status = window.try_wait().unwrap();
    }
    let _ = window.kill();
    let kept = fs::read_dir(folder.join("online")).ok().and_then(|mut sites| sites.next()?.ok()).is_some_and(|site| site.path().join("duel.wasm").is_file());
    let games = fs::read_dir(folder.join("record")).map_or(0, |files| files.count());
    fs::remove_dir_all(&folder).unwrap();
    assert!(status.is_some_and(|status| status.success()), "{status:?}");
    assert!(kept);
    assert_eq!(games, 2);
}

/// What the player chooses is there the next time: the console then opens without its animation.
#[test]
fn the_options_stay() {
    const A: i32 = 27;
    const B: i32 = 6;
    const UP: i32 = 82;
    const DOWN: i32 = 81;
    const LEFT: i32 = 80;
    let folder = folder("options");
    let file = folder.join("data/options.txt");
    let walk = |keys: &[i32]| {
        let keys = keys.iter().map(i32::to_string).collect::<Vec<_>>().join(",");
        let mut window = Command::new(WINDOW).current_dir(&folder).args(["--type", &keys, "--options"]).arg(&file).env("SDL_VIDEO_DRIVER", "dummy").env("SDL_AUDIO_DRIVER", "dummy").spawn().unwrap();
        let begin = Instant::now();
        while begin.elapsed().as_secs() < 30 {
            if let Some(status) = window.try_wait().unwrap() {
                return status.success();
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let _ = window.kill();
        false
    };
    // Skips the start, opens OPTIONS, a quieter sound, no animation, and quits.
    let first = walk(&[A, DOWN, DOWN, A, DOWN, LEFT, UP, UP, A, B, DOWN, A]);
    let kept = fs::read_to_string(&file).unwrap_or_default();
    // Without the animation, the first key already chooses.
    let second = walk(&[UP, A]);
    fs::remove_dir_all(&folder).unwrap();
    assert!(first && second, "{first} {second}");
    assert_eq!(kept, "full-screen=off\nvolume=9\nfewer-pictures=off\nmenu=start+select\nlanguage=\nstart-animation=off\n");
}
