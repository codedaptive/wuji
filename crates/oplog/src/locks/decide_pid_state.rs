use super::{kill_probe_alive, PidState};

pub(crate) fn decide_pid_state(
    pid: u32,
    kernel: impl FnOnce() -> Option<PidState>,
    fallback_kernel: impl FnOnce() -> Option<PidState>,
    kill: impl FnOnce(libc::pid_t) -> Result<(), i32>,
) -> PidState {
    if let Some(state) = kernel().or_else(fallback_kernel) {
        return state;
    }
    if kill_probe_alive(pid, kill) { PidState::Alive(None) } else { PidState::Dead }
}
