use crate::{held_oplog::held_oplog, LogMemory};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{decide_recovery, MarkedRecord, OpRecord, OplogError, RecoverStopped};

pub(crate) fn recover<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, kind: Option<&str>,
) -> Result<Vec<OpRecord>, RecoverStopped> {
    log.check_failure("recover").map_err(|error| RecoverStopped { closed: vec![], error })?;
    let mut settled = Vec::new();
    let held = held_oplog(log, "recover", || {
        let open: Vec<MarkedRecord> = wuji_types::open_unremoted_intents(&log.lock().records)
            .into_iter().filter(|entry| kind.is_none_or(|k| entry.record.kind == k))
            .cloned().collect();
        settled.extend(open.into_iter().map(|entry| settle(log, entry)));
        Ok(())
    });
    let mut closed = Vec::with_capacity(settled.len());
    let mut first_error = None;
    for result in settled {
        match result {
            Ok(record) => closed.push(record),
            Err(error) => { first_error.get_or_insert(error); }
        }
    }
    match first_error.or(held.err()) {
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
