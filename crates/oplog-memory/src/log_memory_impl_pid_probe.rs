use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs, PidProbe};
use wuji_types::PidState;

impl<G: ?Sized + GitRefs + GitHistory> PidProbe for LogMemory<'_, G> {
    fn pid_alive(&self, pid: u32) -> bool {
        matches!(self.pid_state(pid), PidState::Alive(_))
    }

    fn pid_state(&self, pid: u32) -> PidState {
        self.lock().pids.get(&pid).copied().unwrap_or(PidState::Alive(None))
    }
}
