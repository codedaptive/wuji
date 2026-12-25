use crate::{held_oplog::held_oplog, LogMemory};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{decide_recovery, MarkedRecord, OpRecord, OplogError, RecoverStopped};

pub(crate) fn recover<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, kind: Option<&str>,
) -> Result<Vec<OpRecord>, RecoverStopped> {
    let refused = |error| RecoverStopped { closed: vec![], error };
    log.check_failure("recover").map_err(refused)?;
    let settled = held_oplog(log, "recover", || {
        let open: Vec<MarkedRecord> = wuji_types::open_unremoted_intents(&log.lock().records)
            .into_iter().filter(|entry| kind.is_none_or(|k| entry.record.kind == k))
            .cloned().collect();
        Ok(open.into_iter().map(|entry| settle(log, entry)).collect::<Vec<_>>())
    }).map_err(refused)?;
    let mut closed = Vec::with_capacity(settled.len());
    let mut stopped = None;
    for result in settled {
        match result {
            Ok(record) => closed.push(record),
            Err(error) => { stopped.get_or_insert(error); }
        }
    }
    match stopped {
        None => Ok(closed),
        Some(error) => Err(RecoverStopped { closed, error }),
    }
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
