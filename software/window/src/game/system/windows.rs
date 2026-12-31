//! Windows: an AppContainer without any capability, made for the time of a game. Nothing of it is written in the system, and no administrator is
//! needed. The window closes the process in when it starts it: its program does nothing before.
//!
//! What is left to it: the memory and the pipes that it receives, and the files of Windows that every program can read. With an ARM processor, the registry too, to read.

use super::Read;
use crate::game::wire::SHARED_BYTES;
use std::{error::Error, ffi::c_void, fs::File, io::{self, Read as _, Write}, mem::{size_of, zeroed}, os::windows::{ffi::OsStrExt, io::{AsRawHandle, FromRawHandle, OwnedHandle}}, path::Path, ptr::{null, null_mut}, sync::mpsc::{Receiver, RecvTimeoutError, sync_channel}, time::Duration};
use windows_sys::Win32::{Foundation::{HANDLE, HANDLE_FLAG_INHERIT, HMODULE, INVALID_HANDLE_VALUE, SetHandleInformation}, Security::{FreeSid, GetTokenInformation, Isolation::DeriveAppContainerSidFromAppContainerName, PSID, SECURITY_CAPABILITIES, SID_AND_ATTRIBUTES, TOKEN_ALL_ACCESS, TOKEN_QUERY, TokenIsAppContainer}, System::{JobObjects::*, LibraryLoader::{GetModuleHandleW, GetProcAddress}, Memory::*, Pipes::CreatePipe, SystemInformation::{GetWindowsDirectoryW, IMAGE_FILE_MACHINE_ARM64}, SystemServices::SE_GROUP_ENABLED, Threading::*}};

/// The number of the shared memory, for the game process.
const MEMORY: &str = "FABLECART_MEMORY";
const FLAG_ON: u32 = 1;
/// Of `PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY`: strict handles, nothing of the screen (win32k), no extension, no font of a user, no library from the network or from
/// a place that anybody can write, those of the system first.
const POLICY: u64 = 1 << 24 | 1 << 28 | 1 << 32 | 1 << 48 | 1 << 52 | 1 << 56 | 1 << 60;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn checked(result: i32) -> io::Result<()> {
    if result == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// SAFETY: a handle that nobody else closes.
unsafe fn owned(handle: HANDLE) -> OwnedHandle {
    unsafe { OwnedHandle::from_raw_handle(handle.cast()) }
}

pub struct Memory {
    pub start: *mut u8,
    handle: OwnedHandle,
}

impl Memory {
    fn map(handle: OwnedHandle) -> io::Result<Self> {
        // SAFETY: a new place in memory, of the size of the file.
        let view = unsafe { MapViewOfFile(handle.as_raw_handle().cast(), FILE_MAP_READ | FILE_MAP_WRITE, 0, 0, SHARED_BYTES) };
        if view.Value.is_null() { Err(io::Error::last_os_error()) } else { Ok(Self { start: view.Value.cast(), handle }) }
    }

    /// Without a name: only the game process receives it. Its size never changes.
    pub fn create() -> io::Result<Self> {
        // SAFETY: a new object, which belongs to this function.
        let handle = unsafe { CreateFileMappingW(INVALID_HANDLE_VALUE, null(), PAGE_READWRITE, 0, SHARED_BYTES as u32, null()) };
        if handle.is_null() { Err(io::Error::last_os_error()) } else { Self::map(unsafe { owned(handle) }) }
    }

    /// In the game process: the one of the window.
    pub fn given() -> io::Result<Self> {
        let number: usize = std::env::var(MEMORY).ok().and_then(|text| text.parse().ok()).ok_or_else(|| io::Error::other("no shared memory"))?;
        // SAFETY: the window gave this handle with its number.
        Self::map(unsafe { owned(number as HANDLE) })
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        // SAFETY: nothing keeps a pointer to it.
        unsafe { UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: self.start.cast() }) };
    }
}

pub struct Process {
    process: OwnedHandle,
    /// The system ends the process when this closes: also when the window crashes.
    _job: OwnedHandle,
    to: File,
    from: Receiver<Vec<u8>>,
    /// Came, but not read yet.
    left: Vec<u8>,
}

/// The two ends of a pipe: the one for us, then the one for the other process.
fn pipe(we_write: bool) -> io::Result<(OwnedHandle, OwnedHandle)> {
    let (mut read, mut write) = (null_mut(), null_mut());
    // SAFETY: two new handles.
    let (read, write) = unsafe {
        checked(CreatePipe(&mut read, &mut write, null(), 0))?;
        (owned(read), owned(write))
    };
    Ok(if we_write { (write, read) } else { (read, write) })
}

/// Everything ends with it, it holds one process, and this process sees nothing of the desk of the user.
fn job() -> io::Result<OwnedHandle> {
    // SAFETY: a new object, then structures that live long enough.
    unsafe {
        let handle = CreateJobObjectW(null(), null());
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let job = owned(handle);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        limits.BasicLimitInformation.ActiveProcessLimit = 1;
        checked(SetInformationJobObject(handle, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32))?;
        let desk = JOB_OBJECT_UILIMIT_DESKTOP | JOB_OBJECT_UILIMIT_DISPLAYSETTINGS | JOB_OBJECT_UILIMIT_EXITWINDOWS | JOB_OBJECT_UILIMIT_GLOBALATOMS
            | JOB_OBJECT_UILIMIT_HANDLES | JOB_OBJECT_UILIMIT_READCLIPBOARD | JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS | JOB_OBJECT_UILIMIT_WRITECLIPBOARD;
        checked(SetInformationJobObject(handle, JobObjectBasicUIRestrictions, (&raw const desk).cast(), size_of_val(&desk) as u32))?;
        Ok(job)
    }
}

/// Whether Windows translates this program for an ARM processor.
fn translated() -> bool {
    let (mut program, mut computer) = (0, 0);
    // SAFETY: a question about this process.
    unsafe { IsWow64Process2(GetCurrentProcess(), &mut program, &mut computer) != 0 && computer == IMAGE_FILE_MACHINE_ARM64 }
}

/// The identities of a right, as Windows names it. They are never freed: there is one list for each game.
///
/// SAFETY: `library` is kernelbase.
unsafe fn right(library: HMODULE, name: &str) -> io::Result<Vec<SID_AND_ATTRIBUTES>> {
    type Derive = unsafe extern "system" fn(*const u16, *mut *mut PSID, *mut u32, *mut *mut PSID, *mut u32) -> i32;
    unsafe {
        let derive = GetProcAddress(library, c"DeriveCapabilitySidsFromName".as_ptr().cast()).ok_or_else(|| io::Error::other("this Windows cannot close a game in"))?;
        let derive = std::mem::transmute::<unsafe extern "system" fn() -> isize, Derive>(derive);
        let (mut groups, mut group_count, mut identities, mut count) = (null_mut(), 0, null_mut(), 0);
        checked(derive(wide(name).as_ptr(), &mut groups, &mut group_count, &mut identities, &mut count))?;
        Ok((0..count as usize).map(|index| SID_AND_ATTRIBUTES { Sid: *identities.add(index), Attributes: SE_GROUP_ENABLED as u32 }).collect())
    }
}

/// Our own rights without any of them: the ones of a program from the store that asked for nothing. The usual way writes a profile in the account of the user; this one leaves
/// nothing behind, and is what browsers do.
fn closed_token() -> io::Result<OwnedHandle> {
    type Create = unsafe extern "system" fn(HANDLE, *const SECURITY_CAPABILITIES, *mut HANDLE) -> i32;
    // SAFETY: the function has these arguments, and is on every Windows since 8. The identity is freed after it.
    unsafe {
        let library = GetModuleHandleW(wide("kernelbase.dll").as_ptr());
        let create = GetProcAddress(library, c"CreateAppContainerToken".as_ptr().cast()).ok_or_else(|| io::Error::other("this Windows cannot close a game in"))?;
        let create = std::mem::transmute::<unsafe extern "system" fn() -> isize, Create>(create);
        let mut own = null_mut();
        checked(OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &mut own))?;
        let own = owned(own);
        let mut identity = null_mut();
        let result = DeriveAppContainerSidFromAppContainerName(wide("Fablecart.Game").as_ptr(), &mut identity);
        if result != 0 {
            return Err(io::Error::from_raw_os_error(result));
        }
        // What translates our programs for ARM reads the registry: without this right, the process stops before its first line.
        let mut rights = if translated() { right(library, "registryRead")? } else { Vec::new() };
        // Windows refuses the address of an empty list.
        let list = if rights.is_empty() { null_mut() } else { rights.as_mut_ptr() };
        let allowed = SECURITY_CAPABILITIES { AppContainerSid: identity, Capabilities: list, CapabilityCount: rights.len() as u32, Reserved: 0 };
        let mut token = null_mut();
        let done = checked(create(own.as_raw_handle().cast(), &allowed, &mut token));
        FreeSid(identity);
        done.map(|()| owned(token))
    }
}

/// What the new process is given, for as long as it starts.
struct Attributes(Vec<usize>);

impl Attributes {
    fn new(count: u32) -> io::Result<Self> {
        let mut size = 0;
        // SAFETY: the first call only tells the size.
        unsafe {
            InitializeProcThreadAttributeList(null_mut(), count, 0, &mut size);
            let mut room = Self(vec![0; size.div_ceil(size_of::<usize>())]);
            checked(InitializeProcThreadAttributeList(room.list(), count, 0, &mut size))?;
            Ok(room)
        }
    }

    fn list(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.0.as_mut_ptr().cast()
    }

    /// SAFETY: `value` must live until the process is started.
    unsafe fn set<T: ?Sized>(&mut self, what: u32, value: &T) -> io::Result<()> {
        let start: *const T = value;
        checked(unsafe { UpdateProcThreadAttribute(self.list(), 0, what as usize, start.cast::<c_void>(), size_of_val(value), null_mut(), null()) })
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        // SAFETY: made by `new`.
        unsafe { DeleteProcThreadAttributeList(self.list()) };
    }
}

impl Process {
    /// Without its environment, and with no other handle than its two pipes and the shared memory. The arguments are ours: no quotes and no last backslash in them.
    pub fn spawn(program: &Path, arguments: &[&str], memory: &Memory) -> io::Result<Self> {
        let ((to, its_input), (from, its_output)) = (pipe(true)?, pipe(false)?);
        let (job, token) = (job()?, closed_token()?);
        let given: [HANDLE; 3] = [its_input.as_raw_handle().cast(), its_output.as_raw_handle().cast(), memory.handle.as_raw_handle().cast()];
        let jobs: [HANDLE; 1] = [job.as_raw_handle().cast()];
        let file: Vec<u16> = program.as_os_str().encode_wide().chain([0]).collect();
        let mut line = wide(&arguments.iter().fold("fablecart-game".to_owned(), |line, argument| format!("{line} \"{argument}\"")));
        // SAFETY: everything given lives until the end of this function.
        unsafe {
            for handle in given {
                checked(SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT))?;
            }
            let mut attributes = Attributes::new(5)?;
            // Only these, also when another program starts at the same time.
            attributes.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &given)?;
            attributes.set(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;
            attributes.set(PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, &FLAG_ON)?;
            attributes.set(PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY, &POLICY)?;
            // Without it, a container still reads what is open to every program of the store, such as a part of the registry.
            attributes.set(PROC_THREAD_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY, &FLAG_ON)?;

            // Windows itself needs the first one.
            let mut root = [0; 260];
            let count = GetWindowsDirectoryW(root.as_mut_ptr(), root.len() as u32) as usize;
            let mut variables: Vec<u16> = format!("{MEMORY}={}\0SystemRoot=", given[2] as usize).encode_utf16().collect();
            variables.extend(root.iter().take(count).chain(&[0, 0]));

            let mut start: STARTUPINFOEXW = zeroed();
            start.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            start.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            (start.StartupInfo.hStdInput, start.StartupInfo.hStdOutput) = (given[0], given[1]);
            start.lpAttributeList = attributes.list();
            let mut info: PROCESS_INFORMATION = zeroed();
            let flags = EXTENDED_STARTUPINFO_PRESENT | DETACHED_PROCESS | CREATE_UNICODE_ENVIRONMENT;
            checked(CreateProcessAsUserW(token.as_raw_handle().cast(), file.as_ptr(), line.as_mut_ptr(), null(), null(), 1, flags, variables.as_ptr().cast(), root.as_ptr(), &start.StartupInfo, &mut info))?;
            drop(owned(info.hThread));
            Ok(Self { process: owned(info.hProcess), _job: job, to: to.into(), from: listen(from.into()), left: Vec::new() })
        }
    }

    pub fn to(&mut self) -> &mut impl Write {
        &mut self.to
    }

    /// Adds to `bytes` what came, `most` bytes at most. Waits for `wait` at most.
    pub fn read(&mut self, bytes: &mut Vec<u8>, most: usize, wait: Duration) -> Read {
        if self.left.is_empty() {
            match self.from.recv_timeout(wait) {
                Ok(part) => self.left = part,
                Err(RecvTimeoutError::Timeout) => return Read::Nothing,
                Err(RecvTimeoutError::Disconnected) => return Read::End,
            }
        }
        bytes.extend(self.left.drain(..most.min(self.left.len())));
        Read::Some
    }

    /// How it ended.
    pub fn end(&mut self) -> String {
        let mut code = 0;
        // SAFETY: our own handle.
        unsafe {
            WaitForSingleObject(self.process.as_raw_handle().cast(), INFINITE);
            GetExitCodeProcess(self.process.as_raw_handle().cast(), &mut code);
        }
        format!("exit code: {code:#x}")
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: our own handle.
        unsafe { TerminateProcess(self.process.as_raw_handle().cast(), 1) };
    }
}

/// Windows cannot wait for a pipe during a given time: a thread does. It holds a few parts at most: what a hostile process sends in excess stays in the pipe.
fn listen(mut from: File) -> Receiver<Vec<u8>> {
    let (sender, receiver) = sync_channel(4);
    std::thread::spawn(move || {
        let mut part = vec![0; 65536];
        while let Ok(count @ 1..) = from.read(&mut part) {
            if sender.send(part[..count].to_vec()).is_err() {
                break;
            }
        }
    });
    receiver
}

/// The window has already closed the process in: this one only looks, and refuses to play otherwise.
pub fn close_in() -> Result<String, Box<dyn Error>> {
    let (mut token, mut inside, mut size) = (null_mut(), 0u32, 0);
    // SAFETY: a question about this process.
    unsafe {
        checked(OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token))?;
        let token = owned(token);
        checked(GetTokenInformation(token.as_raw_handle().cast(), TokenIsAppContainer, (&raw mut inside).cast(), size_of_val(&inside) as u32, &mut size))?;
    }
    if inside == 1 { Ok("an AppContainer without any capability".into()) } else { Err("this process is not closed in".into()) }
}
