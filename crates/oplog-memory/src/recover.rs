use crate::{held_oplog::held_oplog, LogMemory};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{decide_recovery, MarkedRecord, OpRecord, OplogError};

pub(crate) fn recover<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, kind: Option<&str>,
) -> Result<Vec<OpRecord>, OplogError> {
    log.check_failure("recover")?;
    held_oplog(log, "recover", || {
        let open: Vec<MarkedRecord> = wuji_types::open_unremoted_intents(&log.lock().records)
            .into_iter().filter(|entry| kind.is_none_or(|k| entry.record.kind == k))
            .cloned().collect();
        let settled: Vec<_> = open.into_iter().map(|entry| settle(log, entry)).collect();
        settled.into_iter().collect()
    })
}

fn settle<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, entry: MarkedRecord,
) -> Result<OpRecord, OplogError> {
    let mut refs = Vec::with_capacity(entry.record.moves.len());
    for m in &entry.record.moves {
        refs.push((m.clone(), log.git.read_ref(&m.refname).map_err(OplogError::Git)?));
    }
    let (_, result) = wuji_types::recovery_outcome(
        decide_recovery(&refs), &entry.record.op_id, &entry.record.key,
    )?;
    Ok(log.close(entry, result))
}
