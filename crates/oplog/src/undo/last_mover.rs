use wuji_types::{move_changes, OpPhase, OpRecord};

pub(crate) fn last_mover<'a>(records: &'a [OpRecord], after: usize, refname: &str) -> Option<&'a OpRecord> {
    records
        .iter()
        .enumerate()
        .rev()
        .take_while(|(i, _)| *i > after)
        .map(|(_, r)| r)
        .find(|r| {
            r.phase == OpPhase::Done
                && r.moves.iter().any(|m| m.refname == refname && move_changes(m))
        })
}
