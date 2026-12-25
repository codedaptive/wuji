use wuji_types::{MarkedRecord, Oid, OpPhase};

pub(super) fn restart_repeat_key(records: &[MarkedRecord], zone: &str, start: &Oid) -> Option<String> {
    let last = &records.iter().rev().find(|marked| {
        !marked.is_remote_marked()
            && marked.record.phase == OpPhase::Done
            && marked.record.moves.iter().any(|m| m.refname == zone)
    })?.record;
    (last.kind == "folder-restart" && last.moves.last().is_some_and(|m| m.new == *start))
        .then(|| last.key.clone())
}
