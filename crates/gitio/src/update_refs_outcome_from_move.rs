//! update_refs_outcome_from_move: ccvcslib's answer to question 52 (`move_refs`) as gitio's UpdateRefsOutcome.

use ccvcslib::MoveRefsOutcome;
use wuji_types::UpdateRefsOutcome;

/// Moved is Updated; Stale keeps the ref it names.
pub(crate) fn update_refs_outcome_from_move(outcome: MoveRefsOutcome) -> UpdateRefsOutcome {
    match outcome {
        MoveRefsOutcome::Moved => UpdateRefsOutcome::Updated,
        MoveRefsOutcome::Stale { name } => UpdateRefsOutcome::Stale { refname: name },
    }
}
