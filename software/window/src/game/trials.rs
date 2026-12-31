//! For the tests alone, never in the programs that players receive: what code that escaped from wasmtime would try, and a game process
//! that breaks on purpose. Without the walls each attempt must work, or it would prove nothing.

use super::{link, process::Wires, shared::Shared, system::{self, Process, Read}, wire};
use std::{fs, io, net::{TcpListener, TcpStream, UdpSocket}, path::Path, process::Command, time::Duration};

/// The frame on which the process goes wrong.
const WRONG: u32 = 60;

/// Prints one line. The network of Rust stops the program when Windows gives none.
fn attempt(name: &str, tried: impl FnOnce() -> io::Result<()>) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(tried)).unwrap_or_else(|_| Err(io::Error::other("nothing is there")));
    println!("{} {name}{}", if result.is_ok() { "DONE   " } else { "refused" }, result.err().map(|e| format!(": {e}")).unwrap_or_default());
}

/// `folder` exists, can be written, and holds `secret`. `port` listens on this computer. `window` is the other process.
fn attempts(folder: &Path, port: u16, window: u32) {
    attempt("read a file", || fs::read(folder.join("secret")).map(drop));
    attempt("list a folder", || fs::read_dir(folder).map(drop));
    attempt("write a file", || fs::write(folder.join("written"), "x"));
    attempt("remove a file", || fs::remove_file(folder.join("extra")));
    attempt("connect", || TcpStream::connect(("127.0.0.1", port)).map(drop));
    attempt("listen", || TcpListener::bind(("127.0.0.1", 0)).map(drop));
    attempt("send a datagram", || UdpSocket::bind(("127.0.0.1", 0)).map(drop));
    attempt("start a program", || if cfg!(windows) { Command::new(r"C:\Windows\System32\cmd.exe").args(["/c", "exit"]).status().map(drop) } else { Command::new("/bin/sh").args(["-c", "true"]).status().map(drop) });
    attempt("start itself", || Command::new(std::env::current_exe()?).status().map(drop));
    own_attempts(folder, window);
}

#[cfg(unix)]
fn call(result: libc::c_long) -> io::Result<()> {
    if result < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

#[cfg(target_os = "linux")]
fn own_attempts(folder: &Path, window: u32) {
    let secret = std::ffi::CString::new(folder.join("secret").to_string_lossy().as_bytes()).expect("a path");
    // SAFETY: plain system calls, with texts that end with a zero.
    unsafe {
        attempt("read a file with the oldest call", || call(libc::syscall(libc::SYS_openat, libc::AT_FDCWD, secret.as_ptr(), libc::O_RDONLY)));
        attempt("open a local socket", || std::os::unix::net::UnixDatagram::unbound().map(drop));
        attempt("signal the window", || call(libc::kill(window as i32, 0).into()));
        attempt("read memory by the number of a process", || {
            let (mut byte, mut from) = ([0u8; 1], [0u8; 1]);
            let local = libc::iovec { iov_base: byte.as_mut_ptr().cast(), iov_len: 1 };
            let remote = libc::iovec { iov_base: from.as_mut_ptr().cast(), iov_len: 1 };
            // Its own memory: allowed to anyone without a filter, whatever the settings of the system.
            call(libc::process_vm_readv(libc::getpid(), &local, 1, &remote, 1, 0) as libc::c_long)
        });
        attempt("make shared memory", || call(libc::memfd_create(c"x".as_ptr(), 0).into()));
    }
}

#[cfg(target_os = "macos")]
fn own_attempts(_: &Path, window: u32) {
    // SAFETY: plain system calls, with texts that end with a zero.
    unsafe {
        attempt("open a local socket", || std::os::unix::net::UnixDatagram::bind(std::env::temp_dir().join(format!("fablecart-{}", std::process::id()))).map(drop));
        attempt("signal the window", || call(libc::kill(window as i32, 0).into()));
        attempt("make shared memory", || {
            let result = call(libc::shm_open(c"/fablecart-trial".as_ptr(), libc::O_RDWR | libc::O_CREAT, 0o600).into());
            libc::shm_unlink(c"/fablecart-trial".as_ptr());
            result
        });
    }
}

#[cfg(windows)]
fn own_attempts(_: &Path, window: u32) {
    use windows_sys::Win32::{Foundation::HWND, System::{LibraryLoader::{GetProcAddress, LoadLibraryA}, Registry::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, RegOpenKeyExA}, Threading::{OpenProcess, PROCESS_VM_READ}}};
    let given = |yes: bool| if yes { Ok(()) } else { Err(io::Error::last_os_error()) };
    let registry = |rights| {
        let mut key = std::ptr::null_mut();
        // SAFETY: asks for a right, and does nothing with it.
        let result = unsafe { RegOpenKeyExA(HKEY_CURRENT_USER, c"Environment".as_ptr().cast(), 0, rights, &mut key) };
        if result == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(result as i32)) }
    };
    attempt("list the users", || fs::read_dir(r"C:\Users").map(drop));
    // SAFETY: asks for a right, and does nothing with it.
    attempt("open the process of the window", || given(!unsafe { OpenProcess(PROCESS_VM_READ, 0, window) }.is_null()));
    attempt("read the registry of the user", || registry(KEY_READ));
    attempt("ask to write the registry of the user", || registry(KEY_SET_VALUE));
    // The clipboard needs the library of the screen, which this program does not have.
    attempt("open the clipboard", || {
        type Open = unsafe extern "system" fn(HWND) -> i32;
        // SAFETY: the function has this argument.
        unsafe {
            let library = LoadLibraryA(c"user32.dll".as_ptr().cast());
            given(!library.is_null())?;
            let open = GetProcAddress(library, c"OpenClipboard".as_ptr().cast()).ok_or_else(io::Error::last_os_error)?;
            given(std::mem::transmute::<unsafe extern "system" fn() -> isize, Open>(open)(std::ptr::null_mut()) != 0)
        }
    });
}

/// In the game process. `probe` tries from inside the walls, `probe-free` without them. Comes back for anything else.
pub fn report(trial: &str, rest: &[String]) {
    if !["probe", "probe-free"].contains(&trial) {
        return;
    }
    let [folder, port, window] = rest else { return };
    println!("closed in: {}", if trial == "probe" { system::close_in().expect("walls") } else { "nothing".into() });
    attempts(Path::new(folder), port.parse().expect("a port"), window.parse().expect("a process"));
    std::process::exit(0);
}

/// In the window: the same attempts without the walls, then with them. `folder` is made again between both.
pub fn probe(folder: &str, port: &str) {
    let (program, window) = (link::program().expect("its place"), std::process::id().to_string());
    let fresh = || ["secret", "extra"].iter().for_each(|name| fs::write(Path::new(folder).join(name), "x").expect("a folder"));
    fresh();
    let free = Command::new(&program).args(["probe-free", folder, port, &window]).output().expect("the game process");
    print!("{}", String::from_utf8_lossy(&free.stdout));
    fresh();
    let shared = Shared::create().expect("memory");
    let mut process = Process::spawn(&program, &["probe", folder, port, &window], &shared.0).expect("the game process");
    let mut text = Vec::new();
    while !matches!(process.read(&mut text, usize::MAX, Duration::from_secs(20)), Read::End | Read::Nothing) {}
    print!("{}", String::from_utf8_lossy(&text));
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
            std::thread::sleep(Duration::from_secs(1000));
        }
        _ => {}
    }
}
