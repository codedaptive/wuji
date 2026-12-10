//! status_next: the one next step `ccwuji status` gives in a request folder; an attempt folder's is
//! attempt_status_next.

use super::{StatusPhase, StatusState};
use crate::join::MoveCause;

/// Save's step, for unsaved work and for a folder keep's stalled move, which save finishes before it saves.
const SAVE: &str = "ccwuji save \"<sentence>\"";

/// The step for StatusPhase's phase of the state: a stalled folder move is finished by `ccwuji undo` when an undo
/// left it (an undo of an absorb included), by `ccwuji absorb` when an absorb did, by `ccwuji join` when a rebase
/// did and by `ccwuji save "<sentence>"` when a folder keep did; a paused join by `ccwuji resolve`; unsaved work by
/// `ccwuji save "<sentence>"`; a saved folder with no work yet (its branch still at its base) by making its change,
/// then `ccwuji save`; other saved work not yet joined by `ccwuji join`; a joined request waits for the zone's
/// tests.
pub fn status_next(state: &StatusState) -> String {
    match StatusPhase::from(state) {
        StatusPhase::Stalled => match state.stalled.as_ref().map(|stalled| stalled.cause) {
            Some(MoveCause::Undo | MoveCause::UndoAbsorb) => "ccwuji undo",
            Some(MoveCause::Absorb) => "ccwuji absorb",
            Some(MoveCause::Keep { .. }) => SAVE,
            Some(MoveCause::Rebase) | None => "ccwuji join",
        },
        StatusPhase::Paused => "ccwuji resolve",
        StatusPhase::Unsaved => SAVE,
        StatusPhase::Saved if state.no_work_yet => "make your change, then ccwuji save",
        StatusPhase::Saved => "ccwuji join",
        StatusPhase::Joined => "wait for the zone's tests",
    }
    .to_string()
}
