use crate::log_state::LogState;
use wuji_types::PidState;

#[test]
fn pid_state() {
    for (case, set, expected) in [
        ("unset", None, PidState::Dead),
        ("alive with a start", Some(PidState::Alive(Some(8))), PidState::Alive(Some(8))),
        ("zombie", Some(PidState::Zombie), PidState::Zombie),
        ("alive without a start", Some(PidState::Alive(None)), PidState::Alive(None)),
    ] {
        let mut state = LogState::default();
        if let Some(set) = set {
            state.pids.insert(7, set);
        }
        assert_eq!(state.pid_state(7), expected, "{case}");
    }
}
