use super::{StatusPhase, StatusState, NO_WORK_NEXT};
use crate::join::MoveCause;
use verbs::report::Holder;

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
        StatusPhase::Saved if state.no_work_yet => NO_WORK_NEXT,
        StatusPhase::Saved => "ccwuji join",
        StatusPhase::Joined => Holder::Request.joined_next(),
    }
    .to_string()
}
