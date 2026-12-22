use gitio::Oid;
use oplog::{OpPhase, OpRecord};

pub(super) fn restart_repeat_key(records: &[OpRecord], zone: &str, start: &Oid) -> Option<String> {
    let last = records.iter().rev().find(|record| {
        record.phase == OpPhase::Done && record.moves.iter().any(|m| m.refname == zone)
    })?;
    (last.kind == "folder-restart" && last.moves.last().is_some_and(|m| m.new == *start))
        .then(|| last.key.clone())
}
