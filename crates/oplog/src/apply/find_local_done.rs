use wuji_types::{MarkedRecord, OpPhase};

pub(crate) fn find_local_done<'a>(records: &'a [MarkedRecord], key: &str) -> Option<&'a MarkedRecord> {
    records.iter().find(|m| {
        m.record.phase == OpPhase::Done && m.record.key == key && !m.is_remote_marked()
    })
}
