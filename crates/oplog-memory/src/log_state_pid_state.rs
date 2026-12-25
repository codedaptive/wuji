use crate::log_state::LogState;
use wuji_types::PidState;

impl LogState {
    pub(crate) fn pid_state(&self, pid: u32) -> PidState {
        self.pids.get(&pid).copied().unwrap_or(PidState::Dead)
    }
}
