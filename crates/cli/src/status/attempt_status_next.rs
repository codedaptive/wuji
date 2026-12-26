use super::{StatusState, NO_WORK_NEXT};

pub fn attempt_status_next(state: &StatusState) -> String {
    match (state.saved, state.no_work_yet) {
        (false, _) => "ccwuji save \"<sentence>\"",
        (true, true) => NO_WORK_NEXT,
        (true, false) => "wait for the harness to keep or drop the attempts",
    }
    .to_string()
}
