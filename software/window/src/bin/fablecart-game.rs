//! The process of the game: `fablecart-window` starts it, closes it in, and talks to it through its two pipes.

fn main() {
    let list: Vec<String> = std::env::args().skip(1).collect();
    let [trial, rest @ ..] = &list[..] else {
        eprintln!("this program only serves fablecart-window");
        std::process::exit(2);
    };
    window::game::process::main(trial, rest);
}
