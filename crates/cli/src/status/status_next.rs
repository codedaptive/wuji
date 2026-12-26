//! status_next: the one next step `ccwuji status` gives in a request folder; an attempt folder's is
//! attempt_status_next.

use super::{StatusPhase, StatusState};
use crate::join::MoveCause;
use verbs::report::Holder;

/// Save's step, for unsaved work and for a folder keep's stalled move, which save finishes before it saves.
const SAVE: &str = "ccwuji save \"<sentence>\"";

pub fn status_next(state: &StatusState) -> String {
    match StatusPhase::from(state) {
        StatusPhase::Stalled => match state.stalled.as_ref().map(|stalled| stalled.cause) {
            Some(MoveCause::Undo | MoveCause::UndoAbsorb) => "ccwuji undo",
            Some(MoveCause::Absorb) => "ccwuji absorb",
            Some(MoveCause::Keep { .. }) => SAVE,
            Some(MoveCause::Rebase | MoveCause::FastForward) | None => "ccwuji join",
        },
        StatusPhase::Paused => "ccwuji resolve",
        StatusPhase::Unsaved => SAVE,
        StatusPhase::Saved if state.no_work_yet => "make your change, then ccwuji save",
        StatusPhase::Saved => "ccwuji join",
        StatusPhase::Joined => Holder::Request.joined_next(),
    }
    .to_string()
}
