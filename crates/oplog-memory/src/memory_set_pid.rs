use crate::Memory;
use wuji_types::PidState;

impl Memory {
    pub fn set_pid(&self, pid: u32) {
        let mut state = self.lock();
        state.pid = pid;
        state.pids.insert(pid, PidState::Alive(None));
    }
}
