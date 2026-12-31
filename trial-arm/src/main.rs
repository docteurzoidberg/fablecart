//! Trial: the same attempts without walls, then in an AppContainer without any capability.
use std::{ffi::c_void, fs, io::{self, Read}, mem::{size_of, zeroed}, os::windows::io::{FromRawHandle, OwnedHandle}, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::*, Security::{*, Isolation::DeriveAppContainerSidFromAppContainerName}, System::{JobObjects::*, LibraryLoader::*, Memory::*, Pipes::CreatePipe, Registry::*, Threading::*, SystemInformation::*}};

fn wide(text: &str) -> Vec<u16> { text.encode_utf16().chain([0]).collect() }
fn ok(result: i32) -> io::Result<()> { if result == 0 { Err(io::Error::last_os_error()) } else { Ok(()) } }
fn code(result: u32) -> io::Result<()> { if result == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(result as i32)) } }

/// What a game needs from the processor, step by step.
fn inside() {
    let say = |text: &str| { println!("  {text}"); };
    say("started");
    unsafe {
        let room = VirtualAlloc(null(), 6 << 30, MEM_RESERVE, PAGE_NOACCESS);
        say(&format!("reserve 6 GB: {}", !room.is_null()));
        // mov eax, 42; ret
        for (name, first) in [("write then run", PAGE_READWRITE), ("write and run", PAGE_EXECUTE_READWRITE)] {
            let page = VirtualAlloc(null(), 4096, MEM_COMMIT | MEM_RESERVE, first);
            if page.is_null() { say(&format!("{name}: no memory, {}", io::Error::last_os_error())); continue; }
            std::ptr::copy_nonoverlapping([0xb8u8, 42, 0, 0, 0, 0xc3].as_ptr(), page.cast(), 6);
            let mut old = 0;
            let done = first != PAGE_READWRITE || VirtualProtect(page, 4096, PAGE_EXECUTE_READ, &mut old) != 0;
            say(&format!("{name}: allowed {done}"));
            if done { let run: extern "C" fn() -> i32 = std::mem::transmute(page); say(&format!("{name}: gives {}", run())); }
        }
    }
    say(&format!("a thread: {:?}", std::thread::Builder::new().spawn(|| 7).map(|t| t.join().unwrap_or(0))));
}

fn closed_in(program: &std::path::Path, line: &str, walls: &[&str], wait: u32) -> io::Result<String> {
    unsafe {
        let mut sid: PSID = null_mut();
        let hr = DeriveAppContainerSidFromAppContainerName(wide("Fablecart.Game").as_ptr(), &mut sid);
        if hr != 0 { return Err(io::Error::from_raw_os_error(hr)); }
        // Rights given one by one: "+name" in the list.
        let mut given: Vec<SID_AND_ATTRIBUTES> = Vec::new();
        for name in walls.iter().filter_map(|name| name.strip_prefix('+')) {
            type Derive = unsafe extern "system" fn(*const u16, *mut *mut PSID, *mut u32, *mut *mut PSID, *mut u32) -> i32;
            let derive = GetProcAddress(GetModuleHandleW(wide("kernelbase.dll").as_ptr()), c"DeriveCapabilitySidsFromName".as_ptr().cast());
            let derive: Derive = std::mem::transmute(derive.ok_or(io::Error::other("no DeriveCapabilitySidsFromName"))?);
            let (mut groups, mut group_count, mut sids, mut count) = (null_mut(), 0, null_mut(), 0);
            ok(derive(wide(name).as_ptr(), &mut groups, &mut group_count, &mut sids, &mut count))?;
            for index in 0..count as usize { given.push(SID_AND_ATTRIBUTES { Sid: *sids.add(index), Attributes: 4 }); }
        }
        let caps = SECURITY_CAPABILITIES { AppContainerSid: sid, Capabilities: given.as_mut_ptr(), CapabilityCount: given.len() as u32, Reserved: 0 };
        let inherit = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: null_mut(), bInheritHandle: 1 };
        let (mut from, mut to) = (null_mut(), null_mut());
        ok(CreatePipe(&mut from, &mut to, &inherit, 0))?;
        ok(SetHandleInformation(from, HANDLE_FLAG_INHERIT, 0))?;
        let job = CreateJobObjectW(null(), null());
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        limits.BasicLimitInformation.ActiveProcessLimit = 1;
        ok(SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32))?;
        let ui: u32 = 0xff;
        ok(SetInformationJobObject(job, JobObjectBasicUIRestrictions, (&raw const ui).cast(), 4))?;

        let mut size = 0;
        InitializeProcThreadAttributeList(null_mut(), 6, 0, &mut size);
        let mut room = vec![0usize; size / 8 + 1];
        let list: LPPROC_THREAD_ATTRIBUTE_LIST = room.as_mut_ptr().cast();
        ok(InitializeProcThreadAttributeList(list, 6, 0, &mut size))?;
        let set = |what: u32, value: *const c_void, size: usize| ok(UpdateProcThreadAttribute(list, 0, what as usize, value, size, null_mut(), null()));
        let handles = [to];
        let (opt_out, no_child): (u32, u32) = (1, 1);
        // Strict handles, no win32k, no extension, no other font, no library of the network or of a low origin, system libraries first.
        let on = |name: &str| walls.contains(&name);
        let policy: u64 = POLICIES.iter().filter(|(name, _)| on(name)).map(|(_, bit)| 1u64 << bit).sum();
        let jobs = [job];
        set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handles.as_ptr().cast(), size_of_val(&handles))?;
        if on("no child") { set(PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, (&raw const no_child).cast(), 4)?; }
        if policy != 0 { set(PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY, (&raw const policy).cast(), 8)?; }
        if on("job") { set(PROC_THREAD_ATTRIBUTE_JOB_LIST, jobs.as_ptr().cast(), size_of_val(&jobs))?; }
        if on("fewer rights") { set(PROC_THREAD_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY, (&raw const opt_out).cast(), 4)?; }

        let mut start: STARTUPINFOEXW = zeroed();
        start.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        start.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        start.StartupInfo.hStdOutput = to;
        start.lpAttributeList = list;
        let mut info: PROCESS_INFORMATION = zeroed();
        let mut root = [0u16; 260];
        let count = GetWindowsDirectoryW(root.as_mut_ptr(), 260) as usize;
        let mut variables: Vec<u16> = "SystemRoot=".encode_utf16().collect();
        variables.extend(&root[..count]);
        variables.extend([0, 0]);
        let program = wide(program.to_str().unwrap());
        let mut line = wide(line);
        type Make = unsafe extern "system" fn(HANDLE, *const SECURITY_CAPABILITIES, *mut HANDLE) -> i32;
        let make = GetProcAddress(GetModuleHandleW(wide("kernelbase.dll").as_ptr()), c"CreateAppContainerToken".as_ptr().cast());
        let make: Make = std::mem::transmute(make.ok_or(io::Error::other("no CreateAppContainerToken"))?);
        let (mut own, mut closed) = (null_mut(), null_mut());
        ok(OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &mut own))?;
        ok(make(own, &caps, &mut closed)).map_err(|e| io::Error::other(format!("token: {e}")))?;
        let token = if on("container") { closed } else { own };
        ok(CreateProcessAsUserW(token, program.as_ptr(), line.as_mut_ptr(), null(), null(), 1, EXTENDED_STARTUPINFO_PRESENT | DETACHED_PROCESS | CREATE_UNICODE_ENVIRONMENT, variables.as_ptr().cast(), wide("C:\\").as_ptr(), &start.StartupInfo, &mut info))?;
        CloseHandle(to);
        WaitForSingleObject(info.hProcess, wait);
        let mut end = 0;
        GetExitCodeProcess(info.hProcess, &mut end);
        TerminateProcess(info.hProcess, 1);
        let mut text = String::new();
        fs::File::from(OwnedHandle::from_raw_handle(from.cast())).read_to_string(&mut text)?;
        CloseHandle(job);
        Ok(format!("{text}  end code {end:#x}"))
    }
}

const POLICIES: [(&str, u32); 7] = [("strict handles", 24), ("no screen", 28), ("no extension", 32), ("no font", 48), ("no remote", 52), ("no low", 56), ("system first", 60)];
const OTHERS: [&str; 4] = ["container", "fewer rights", "no child", "job"];

fn main() {
    if std::env::args().nth(1).as_deref() == Some("inside") { return inside(); }
    let own = std::env::current_exe().unwrap();
    let game = std::env::args().nth(1).map(std::path::PathBuf::from);
    let all: Vec<&str> = OTHERS.into_iter().chain(POLICIES.iter().map(|(name, _)| *name)).collect();
    let show = |title: String, walls: &[&str]| {
        println!("== {title}");
        println!("{}", closed_in(&own, "wall inside", walls, 10000).unwrap_or_else(|e| format!("  cannot start: {e}")));
        if let Some(game) = &game {
            println!("  the program of the game, idle: {}", closed_in(game, "game none", walls, 2500).unwrap_or_else(|e| format!("cannot start: {e}")).trim());
        }
    };
    show("everything".into(), &all);
    let rights = ["+registryRead", "+lpacCom", "+lpacAppExperience", "+lpacCryptoServices", "+lpacInstrumentation", "+lpacIdentityServices", "+lpacSessionManagement", "+lpacServicesManagement", "+lpacPackageManagerOperations", "+lpacDeviceAccess", "+lpacPayments", "+lpacClipboard", "+lpacIME", "+lpacMedia", "+lpacPnPNotifications", "+lpacPrinting", "+lpacWebPlatform", "+lpacEnterprisePolicyChangeNotifications", "+lpacAppServices"];
    for one in rights { show(format!("everything, {one}"), &[&all[..], &[one]].concat()); }
    show("everything, and all these rights".into(), &[&all[..], &rights[..]].concat());
    // What the system says of its own files.
    for file in [r"C:\Windows\System32\xtajit64.dll", r"C:\Windows\System32\xtajit64se.dll", r"C:\Windows\XtaCache", r"C:\Windows\System32\ntdll.dll", r"C:\Windows\System32\kernel32.dll"] {
        let answer = std::process::Command::new(r"C:\Windows\System32\icacls.exe").arg(file).output().unwrap();
        println!("== {file}\n{}", String::from_utf8_lossy(&answer.stdout));
    }
}
