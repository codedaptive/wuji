use crate::Memory;
use wuji_types::PidState;

impl Memory {
    pub fn set_pid_state(&self, pid: u32, state: PidState) {
        self.lock().pids.insert(pid, state);
    }
}
