//! The OS answer to "is this process alive?", with no program found on PATH. On Unix it calls `kill(pid, 0)` through
//! libc and kill_probe_alive reads the answer; on Windows it runs `%SystemRoot%\System32\tasklist.exe /FI "PID eq
//! <pid>" /FO CSV /NH` by that absolute path and tasklist_pid_alive reads the rows.
//! It holds the crate's one `kill` `unsafe` call: std has no kill, so the call goes through libc's FFI binding.
//! No unit test: it asks about a real process. The crate's integration tests (tests/oplog/locks.rs) cover the Unix
//! probe: this process is alive, a waited-for child is not, pid 0 is alive. The Windows probe is proven by the
//! Windows run; its CSV reading by tasklist_pid_alive's unit test and its path by system32_program's.

use super::PidProbe;
#[cfg(unix)]
use super::kill_probe_alive;
#[cfg(not(unix))]
use super::{system32_program, tasklist_pid_alive};

/// The pid probe that asks the OS.
pub struct KillPidProbe;

impl PidProbe for KillPidProbe {
    /// Calls `kill(pid, 0)` through libc: ESRCH means dead, any other answer alive. Pid 0, or a pid beyond `pid_t`,
    /// is alive with no call.
    #[cfg(unix)]
    fn pid_alive(&self, pid: u32) -> bool {
        kill_probe_alive(pid, |p| {
            // SAFETY: kill with signal 0 sends nothing and only checks the pid; it takes two integers and touches
            // no memory of ours.
            if unsafe { libc::kill(p, 0) } == 0 {
                Ok(())
            } else {
                Err(std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
            }
        })
    }

    /// Runs `%SystemRoot%\System32\tasklist.exe` by that absolute path and reads its rows. A SystemRoot that is not an
    /// absolute folder, a tasklist that cannot be run, or one that fails, answers alive: a lock is never taken over
    /// on doubt.
    #[cfg(not(unix))]
    fn pid_alive(&self, pid: u32) -> bool {
        let Some(tasklist) = system32_program(std::env::var_os("SystemRoot").as_deref(), "tasklist.exe") else {
            return true;
        };
        match std::process::Command::new(tasklist)
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
        {
            Ok(out) => tasklist_pid_alive(out.status.success(), &out.stdout, pid),
            Err(_) => true,
        }
    }
}
