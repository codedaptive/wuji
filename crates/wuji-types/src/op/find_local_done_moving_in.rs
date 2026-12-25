use super::{MarkedRecord, OpPhase};

pub fn find_local_done_moving_in<'a>(
    records: &'a [MarkedRecord],
    refname: &str,
) -> Option<&'a MarkedRecord> {
    records.iter().rev().find(|m| {
        m.record.phase == OpPhase::Done
            && !m.is_remote_marked()
            && m.record.moves.iter().any(|mv| mv.refname == refname)
    })
}
