use wuji_types::{find_local_done_moving_in, MarkedRecord, Oid};

pub(super) fn restart_repeat_key(records: &[MarkedRecord], zone: &str, start: &Oid) -> Option<String> {
    let last = &find_local_done_moving_in(records, zone)?.record;
    (last.kind == "folder-restart" && last.moves.last().is_some_and(|m| m.new == *start))
        .then(|| last.key.clone())
}
