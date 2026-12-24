use super::{OpPhase, OpRecord};

pub fn find_done_in<'a, R>(
    records: &'a [R],
    key: &str,
    record: fn(&R) -> &OpRecord,
) -> Option<&'a R> {
    records.iter().find(|item| {
        let r = record(item);
        r.phase == OpPhase::Done && r.key == key
    })
}
