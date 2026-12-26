use super::UndoChoice;
use verbs::report::{ExitCode, Holder, Report};

const NOTHING_CHANGED: &str = "nothing was changed";

pub fn undo_refusal(choice: &UndoChoice, holder: Holder) -> Option<Report> {
    match choice {
        UndoChoice::Nothing | UndoChoice::Step { .. } | UndoChoice::AlreadyUndone { .. } => None,
        UndoChoice::ZoneOwns { op_id } => Some(refused(
            format!("op {op_id} is a completed join: the zone owns it now"),
            Some(holder.overseer()),
            format!("ask {} to back out op {op_id}", holder.overseer()),
        )),
        UndoChoice::Resolved { op_id } => Some(refused(
            format!("op {op_id} resolved a join before Wuji recorded the paused join, so undo cannot put it back"),
            None,
            "change the files, ccwuji save, then ccwuji join".to_string(),
        )),
        UndoChoice::NotAStep { op_id, kind } => Some(refused(
            format!("op {op_id} is a {kind}: only a save, a rebase or a resolve of this folder can be undone"),
            None,
            "ccwuji status".to_string(),
        )),
    }
}

fn refused(why: String, owner: Option<&str>, next: String) -> Report {
    Report {
        verb: "undo".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![why, NOTHING_CHANGED.to_string()],
        owner: owner.map(str::to_string),
        next,
        fields: Vec::new(),
    }
}
