//! On macOS and Linux the kernel supplies state and start together. Elsewhere on Unix, or when that
//! information is unavailable, only ESRCH from kill(pid, 0) proves a pid dead. Windows uses tasklist.
//! Real probes are covered by tests/oplog/locks.rs and tests/oplog/zombie_holder.rs.

use super::PidProbe;
#[cfg(unix)]
use super::{kill_probe_alive, PidState};
#[cfg(not(unix))]
use super::{system32_program, tasklist_pid_alive};

/// The pid probe that asks the OS.
pub struct KillPidProbe;

impl PidProbe for KillPidProbe {
    #[cfg(unix)]
    fn pid_alive(&self, pid: u32) -> bool {
        matches!(self.pid_state(pid), PidState::Alive(_))
    }

    #[cfg(unix)]
    fn pid_state(&self, pid: u32) -> PidState {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(state) = super::process_info::process_info(pid) {
            return state;
        }
        let alive = kill_probe_alive(pid, |p| {
            // SAFETY: kill with signal 0 sends nothing and only checks the pid; it takes two integers and touches
            // no memory of ours.
            if unsafe { libc::kill(p, 0) } == 0 {
                Ok(())
            } else {
                Err(std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
            }
        });
        if alive { PidState::Alive(None) } else { PidState::Dead }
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
