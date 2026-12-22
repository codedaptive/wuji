use crate::Memory;
use wuji_api::PidProbe;
use wuji_types::PidState;

impl PidProbe for Memory {
    fn pid_alive(&self, pid: u32) -> bool {
        matches!(self.pid_state(pid), PidState::Alive(_))
    }

    fn pid_state(&self, pid: u32) -> PidState {
        self.lock().pids.get(&pid).copied().unwrap_or(PidState::Dead)
    }
}
