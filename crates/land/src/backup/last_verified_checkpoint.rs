use wuji_types::{MarkedRecord, Oid, OpPhase};

pub(crate) fn last_verified_checkpoint(
    records: &[MarkedRecord], kind: &str, remote: &str, refname: &str,
) -> Option<Oid> {
    records
        .iter()
        .rev()
        .filter(|m| {
            m.record.phase == OpPhase::Done && m.record.kind == kind && m.remote.as_deref() == Some(remote)
        })
        .find_map(|m| m.record.moves.iter().find(|mv| mv.refname == refname).map(|mv| mv.new.clone()))
}
