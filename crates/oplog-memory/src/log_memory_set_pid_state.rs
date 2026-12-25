use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::PidState;

impl<G: ?Sized + GitRefs + GitHistory> LogMemory<'_, G> {
    pub fn set_pid_state(&self, pid: u32, state: PidState) {
        self.lock().pids.insert(pid, state);
    }
}
