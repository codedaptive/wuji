use crate::join::PendingMove;

pub(crate) fn checkout_finished_move_line(branch: &str, finished: &PendingMove) -> String {
    format!("the folder stands at {branch}'s tip, where a join moved it: {} -> {}", finished.old, finished.new)
}
