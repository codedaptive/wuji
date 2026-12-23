use super::formatter_wait::FormatterWait;
use super::leader_state::LeaderState;

#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn decide_job_end(leader: LeaderState, job_ended: bool, step: FormatterWait) -> bool {
    if job_ended {
        return false;
    }
    match leader {
        LeaderState::ExitedUnreaped | LeaderState::Reaped => true,
        LeaderState::Running => step == FormatterWait::Kill,
    }
}
