use super::formatter_wait::FormatterWait;
use super::leader_state::LeaderState;

#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) fn decide_group_kill(leader: LeaderState, group_killed: bool, step: FormatterWait) -> bool {
    if group_killed {
        return false;
    }
    match leader {
        LeaderState::ExitedUnreaped => true,
        LeaderState::Running => step == FormatterWait::Kill,
        LeaderState::Reaped => false,
    }
}
