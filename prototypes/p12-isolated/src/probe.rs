//! What code that escaped from wasmtime would try. Each attempt says whether it worked: without the sandbox, all of them must.

use std::{ffi::CString, fs, io, net::{TcpListener, TcpStream, UdpSocket}, os::unix::net::UnixDatagram, path::Path, process::Command};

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
