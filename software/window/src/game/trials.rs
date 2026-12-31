//! For the tests alone, never in the program that players receive: what code that escaped from wasmtime would try, and a game process
//! that breaks on purpose. Without the sandbox each attempt must work, or it would prove nothing.

use super::{process::Wires, sandbox, wire};
use std::{ffi::CString, fs, io, net::{TcpListener, TcpStream, UdpSocket}, os::unix::net::UnixDatagram, path::Path, process::Command};

/// The frame on which the process goes wrong.
const WRONG: u32 = 60;

fn call(result: libc::c_long) -> io::Result<()> {
    if result < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// `folder` exists, can be written, and holds `secret`. `port` listens on this computer. `window` is the other process.
pub fn attempts(folder: &Path, port: u16, window: i32) -> Vec<(&'static str, io::Result<()>)> {
    let secret = CString::new(folder.join("secret").to_string_lossy().as_bytes()).expect("a path");
    // SAFETY: plain system calls, with texts that end with a zero.
    unsafe {
        vec![
            ("read a file", fs::read(folder.join("secret")).map(drop)),
            ("read a file with the oldest call", call(libc::syscall(libc::SYS_openat, libc::AT_FDCWD, secret.as_ptr(), libc::O_RDONLY))),
            ("list a folder", fs::read_dir(folder).map(drop)),
            ("write a file", fs::write(folder.join("written"), "x")),
            ("remove a file", fs::remove_file(folder.join("extra"))),
            ("connect", TcpStream::connect(("127.0.0.1", port)).map(drop)),
            ("listen", TcpListener::bind(("127.0.0.1", 0)).map(drop)),
            ("send a datagram", UdpSocket::bind(("127.0.0.1", 0)).map(drop)),
            ("open a local socket", UnixDatagram::unbound().map(drop)),
            ("start a program", Command::new("/bin/sh").args(["-c", "true"]).status().map(drop)),
            ("signal the window", call(libc::kill(window, 0).into())),
            ("read memory by the number of a process", {
                let (mut byte, mut from) = ([0u8; 1], [0u8; 1]);
                let local = libc::iovec { iov_base: byte.as_mut_ptr().cast(), iov_len: 1 };
                let remote = libc::iovec { iov_base: from.as_mut_ptr().cast(), iov_len: 1 };
                // Its own memory: allowed to anyone without a filter, whatever the settings of the system.
                call(libc::process_vm_readv(libc::getpid(), &local, 1, &remote, 1, 0) as libc::c_long)
            }),
            ("make shared memory", call(libc::memfd_create(c"x".as_ptr(), 0).into())),
        ]
    }
}

/// `probe` tries from inside the walls, `probe-free` without them. Comes back for anything else.
pub fn report(trial: &str, rest: &[String]) {
    if !["probe", "probe-free"].contains(&trial) {
        return;
    }
    // SAFETY: asks who started this process.
    let window = unsafe { libc::getppid() };
    let (folder, port) = (Path::new(&rest[0]), rest[1].parse().expect("a port"));
    println!("closed in: {}", if trial == "probe" { sandbox::enter().expect("a sandbox") } else { "nothing".into() });
    for (name, result) in attempts(folder, port, window) {
        println!("{} {name}{}", if result.is_ok() { "DONE   " } else { "refused" }, result.err().map(|e| format!(": {e}")).unwrap_or_default());
    }
    std::process::exit(0);
}

/// What a broken or hostile game process could do to the window.
pub fn go_wrong(trial: &str, frame: u32, wires: &mut Wires) {
    if frame != WRONG {
        return;
    }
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
