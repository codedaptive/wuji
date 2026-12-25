use wuji_types::{OpPhase, OpRecord};

pub fn find_undo_target(records: &[OpRecord], scope: &[String]) -> Option<usize> {
    records.iter().rposition(|r| {
        r.phase == OpPhase::Done && r.moves.iter().any(|m| scope.contains(&m.refname))
    })
}
