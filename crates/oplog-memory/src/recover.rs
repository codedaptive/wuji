use crate::{held_oplog::held_oplog, LogMemory};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{decide_recovery, MarkedRecord, OpRecord, OplogError};

pub(crate) fn recover<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>,
) -> Result<Vec<OpRecord>, OplogError> {
    log.check_failure("recover")?;
    held_oplog(log, "recover", || {
        let open: Vec<MarkedRecord> = wuji_types::open_intents_in(&log.lock().records, |m| &m.record)
            .into_iter().filter(|m| m.remote.is_none()).cloned().collect();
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
