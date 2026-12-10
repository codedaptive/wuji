//! The lines and --json fields of a report that say a pending folder move was finished or found already done: a
//! join rebase's, a joined partner request's, an undo's, an absorb's, an undo's of an absorb or a folder keep's.
//! Shell API: save_part, resolve_report and save_report call it.

use super::{MoveCause, PendingMove};
use crate::report::OutValue;

/// Lines, when there was a move: for cause Rebase "the folder stands at the last rebase's tip: <old> -> <new>", for
/// cause Undo "the folder stands where the undo put the branch back: <old> -> <new>", for cause Absorb "the folder's
/// index stands at the absorb's tip: <old> -> <new>", for cause UndoAbsorb "the folder's index stands where the undo
/// put the branch back: <old> -> <new>", for cause Keep of attempt k "the folder stands at folder keep <k>'s tip:
/// <old> -> <new>"; none without a move. Fields in
/// order: finished_move_from and finished_move_to, the move's old and new tips (Null when no move was pending).
pub fn finished_move_part(finished: Option<&PendingMove>) -> (Vec<String>, Vec<(String, OutValue)>) {
    let lines = finished
        .map(|moved| {
            let stands = match moved.cause {
                MoveCause::Rebase => "the folder stands at the last rebase's tip".to_string(),
                MoveCause::Undo => "the folder stands where the undo put the branch back".to_string(),
                MoveCause::Absorb => "the folder's index stands at the absorb's tip".to_string(),
                MoveCause::UndoAbsorb => "the folder's index stands where the undo put the branch back".to_string(),
                MoveCause::Keep { attempt } => format!("the folder stands at folder keep {attempt}'s tip"),
            };
            format!("{stands}: {} -> {}", moved.old, moved.new)
        })
        .into_iter()
        .collect();
    let tip = |pick: fn(&PendingMove) -> String| finished.map_or(OutValue::Null, |moved| OutValue::Text(pick(moved)));
    let fields = vec![
        ("finished_move_from".to_string(), tip(|moved| moved.old.to_string())),
        ("finished_move_to".to_string(), tip(|moved| moved.new.to_string())),
    ];
    (lines, fields)
}
