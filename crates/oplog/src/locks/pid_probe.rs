//! The process facts a lock taker can ask for. decide_lock_staleness_tests covers their interpretation.

use super::PidState;

/// Answers about processes on this host.
pub trait PidProbe {
    /// True when the process can still run, or when unsure.
    fn pid_alive(&self, pid: u32) -> bool;

    /// Probes without process metadata can still report a dead pid.
    fn pid_state(&self, pid: u32) -> PidState {
        if self.pid_alive(pid) { PidState::Alive(None) } else { PidState::Dead }
    }
}
