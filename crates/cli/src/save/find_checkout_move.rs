use wuji_types::{Oid, OpPhase, ValuedRecord};

use crate::join::{find_pending_move, MoveCause, PendingMove};

pub(crate) fn find_checkout_move(records: &[ValuedRecord], branch_ref: &str, tip: &Oid) -> Option<PendingMove> {
    find_pending_move(records, branch_ref, Some(tip))
        .filter(|pending| pending.cause == MoveCause::Rebase)
        .or_else(|| moved_forward(records, branch_ref, tip))
}

fn moved_forward(records: &[ValuedRecord], branch_ref: &str, tip: &Oid) -> Option<PendingMove> {
    let mut done = records.iter().rev().map(|valued| &valued.record).filter(|record| record.phase == OpPhase::Done);
    let (record, last) = done.find_map(|record| {
        let last = record.moves.iter().find(|one| one.refname == branch_ref && one.old.as_ref() != Some(&one.new))?;
        Some((record, last))
    })?;
    if record.kind != "join-fast-forward" || last.new != *tip {
        return None;
    }
    Some(PendingMove {
        request_ref: branch_ref.to_string(),
        old: last.old.clone()?,
        new: last.new.clone(),
        op_id: record.op_id.clone(),
        folder_tree: None,
        cause: MoveCause::FastForward,
    })
}
