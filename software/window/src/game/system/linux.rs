//! Linux: memory without a name, and a process that takes every right away from itself: no file, no connection, no other program. What is
//! already open stays open.
//!
//! Two walls, because each has holes. Landlock refuses files and connections, whatever the call. The list of calls
//! refuses everything that a game does not need, also on a system without Landlock.

use super::unix::{SHARED_FD, checked, map};
pub use super::unix::Process;
use crate::game::wire::SHARED_BYTES;
use landlock::{ABI, Access, AccessFs, AccessNet, CompatLevel, Compatible, Ruleset, RulesetAttr, RulesetStatus, Scope};
use seccompiler::{BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter, SeccompRule, apply_filter_all_threads};
use std::{collections::BTreeMap, error::Error, io, os::fd::{AsRawFd, FromRawFd, OwnedFd}};

pub struct Memory {
    pub start: *mut u8,
    pub fd: OwnedFd,
}

impl Memory {
    /// The size cannot change any more: a game process that shortens the file would make the window crash.
    pub fn create() -> io::Result<Self> {
        // SAFETY: plain system calls, on a file that this function owns.
        unsafe {
            let fd = OwnedFd::from_raw_fd(checked(libc::memfd_create(c"fablecart".as_ptr(), libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING))?);
            checked(libc::ftruncate(fd.as_raw_fd(), SHARED_BYTES as libc::off_t))?;
            checked(libc::fcntl(fd.as_raw_fd(), libc::F_ADD_SEALS, libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_SEAL))?;
            map(fd)
        }
    }

    /// In the game process: the one of the window. Everything else that would be open is closed.
    pub fn given() -> io::Result<Self> {
        // SAFETY: closes what the window did not mean to give, before anything is opened here. The window put the memory there.
        unsafe {
            libc::syscall(libc::SYS_close_range, SHARED_FD + 1, libc::c_uint::MAX, 0);
            map(OwnedFd::from_raw_fd(SHARED_FD))
        }
    }
}

/// Calls without conditions: memory, threads, the clock, and what is already open.
const ALLOWED: &[libc::c_long] = &[
    libc::SYS_read, libc::SYS_write, libc::SYS_writev, libc::SYS_close, libc::SYS_exit, libc::SYS_exit_group,
    libc::SYS_mmap, libc::SYS_munmap, libc::SYS_mprotect, libc::SYS_mremap, libc::SYS_madvise, libc::SYS_brk,
    libc::SYS_futex, libc::SYS_sched_yield, libc::SYS_sched_getaffinity, libc::SYS_set_robust_list, libc::SYS_rseq, libc::SYS_gettid, libc::SYS_getpid,
    libc::SYS_rt_sigaction, libc::SYS_rt_sigprocmask, libc::SYS_rt_sigreturn, libc::SYS_sigaltstack, libc::SYS_restart_syscall,
    libc::SYS_clock_gettime, libc::SYS_clock_nanosleep, libc::SYS_nanosleep, libc::SYS_getrandom,
    // Compiled code must reach every processor on ARM.
    libc::SYS_membarrier,
];

fn only(argument: u8, length: SeccompCmpArgLen, operator: SeccompCmpOp, value: u64) -> Result<Vec<SeccompRule>, seccompiler::Error> {
    Ok(vec![SeccompRule::new(vec![SeccompCondition::new(argument, length, operator, value)?])?])
}

fn filters() -> Result<[BpfProgram; 2], Box<dyn Error>> {
    let arch = std::env::consts::ARCH.try_into()?;
    let mut rules: BTreeMap<libc::c_long, Vec<SeccompRule>> = ALLOWED.iter().map(|call| (*call, Vec::new())).collect();
    // A thread of this process, never another process.
    let thread = libc::CLONE_THREAD as u64;
    rules.insert(libc::SYS_clone, only(0, SeccompCmpArgLen::Qword, SeccompCmpOp::MaskedEq(thread), thread)?);
    // Signals to itself only: this is how Rust stops a program that failed.
    rules.insert(libc::SYS_tgkill, only(0, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, u64::from(std::process::id()))?);
    // The name of a thread.
    rules.insert(libc::SYS_prctl, only(0, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, libc::PR_SET_NAME as u64)?);
    rules.insert(libc::SYS_clone3, Vec::new());
    let refuse = SeccompFilter::new(rules, SeccompAction::Errno(libc::EPERM as u32), SeccompAction::Allow, arch)?;
    // The options of this call are in memory, where a filter cannot read them: the other filter says that it does not exist, and
    // the system library then uses `clone`.
    let missing = BTreeMap::from([(libc::SYS_clone3, Vec::new())]);
    let absent = SeccompFilter::new(missing, SeccompAction::Allow, SeccompAction::Errno(libc::ENOSYS as u32), arch)?;
    Ok([absent.try_into()?, refuse.try_into()?])
}

/// Closes the process in. Says what the system could do.
pub fn close_in() -> Result<String, Box<dyn Error>> {
    // SAFETY: plain system calls about this process.
    unsafe {
        // The window is gone: nothing to play for.
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
        libc::prctl(libc::PR_SET_DUMPABLE, 0);
        let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        libc::setrlimit(libc::RLIMIT_CORE, &none);
    }
    let abi = ABI::V6;
    let status = Ruleset::default()
        .set_compatibility(CompatLevel::BestEffort)
        .handle_access(AccessFs::from_all(abi))?
        .handle_access(AccessNet::from_all(abi))?
        .scope(Scope::from_all(abi))?
        .create()?
        .restrict_self()?;
    // The first one to refuse wins: a call allowed by one is still seen by the other.
    for filter in filters()? {
        apply_filter_all_threads(&filter)?;
    }
    Ok(match status.ruleset {
        RulesetStatus::FullyEnforced => "files, connections and calls",
        RulesetStatus::PartiallyEnforced => "calls, and a part of files and connections",
        RulesetStatus::NotEnforced => "calls only: this system has no Landlock",
    }.into())
}
