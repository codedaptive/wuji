//! The Unix pid probe's decision: what `kill(pid, 0)` answers, read as "is the process alive?", leaning to alive.
//! The system call comes in as a closure, so the decision is pure and unit-tested without a real process.

/// Alive unless `kill` fails with ESRCH (no such process). Any other failure, such as EPERM (the process is another
/// user's), is alive. A pid of 0, or one that does not fit a `pid_t`, is alive without calling `kill`: kill would
/// read 0 or a negative pid as a process group.
pub(crate) fn kill_probe_alive(pid: u32, kill: impl FnOnce(libc::pid_t) -> Result<(), i32>) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return true;
    };
    if pid == 0 {
        return true;
    }
    match kill(pid) {
        Ok(()) => true,
        Err(errno) => errno != libc::ESRCH,
    }
}
