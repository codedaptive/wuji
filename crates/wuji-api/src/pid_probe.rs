use wuji_types::PidState;

pub trait PidProbe {
    fn pid_alive(&self, pid: u32) -> bool;

    fn pid_state(&self, pid: u32) -> PidState {
        if self.pid_alive(pid) { PidState::Alive(None) } else { PidState::Dead }
    }
}
