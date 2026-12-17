use super::PidProbe;
#[cfg(unix)]
use super::{decide_pid_state, PidState};
#[cfg(not(unix))]
use super::{system32_program, tasklist_pid_alive};

pub struct KillPidProbe;

impl PidProbe for KillPidProbe {
    #[cfg(unix)]
    fn pid_alive(&self, pid: u32) -> bool {
        matches!(self.pid_state(pid), PidState::Alive(_))
    }

    #[cfg(unix)]
    fn pid_state(&self, pid: u32) -> PidState {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let kernel = || super::process_info::process_info(pid);
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let kernel = || None;
        #[cfg(target_os = "macos")]
        let fallback = || super::sysctl_process_info(pid);
        #[cfg(not(target_os = "macos"))]
        let fallback = || None;
        decide_pid_state(pid, kernel, fallback, |p| {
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
