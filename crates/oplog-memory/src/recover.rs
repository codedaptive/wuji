use crate::LogMemory;
use std::{collections::HashSet, time::Duration};
use wuji_api::{GitHistory, GitRefs, LogOps};
use wuji_types::{
    decide_recovery, HeldLockError, LockName, OpPhase, OpRecord, OpResult, OplogError,
    RecoveryDecision, ValuedRecord,
};

pub(crate) fn recover<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>,
) -> Result<Vec<OpRecord>, OplogError> {
    log.check_failure("recover")?;
    log.with_lock_waiting(&LockName::Oplog, "recover", Duration::ZERO, || {
        let open = {
            let state = log.lock();
            let mut seen = HashSet::new();
            state.records.iter().rev().filter(|entry| {
                seen.insert(&entry.record.op_id) && entry.record.phase == OpPhase::Intent
            }).cloned().collect::<Vec<_>>()
        };
        let settled: Vec<_> = open.into_iter().rev().map(|entry| settle(log, entry)).collect();
        settled.into_iter().collect()
    }).map_err(|error| match error {
        HeldLockError::Lock(error) => OplogError::Lock(error),
        HeldLockError::Work(error) | HeldLockError::Oplog(error) => error,
    })
}

fn settle<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, entry: ValuedRecord,
) -> Result<OpRecord, OplogError> {
    let mut refs = Vec::with_capacity(entry.record.moves.len());
    for m in &entry.record.moves {
        refs.push((m.clone(), log.git.read_ref(&m.refname).map_err(OplogError::Git)?));
    }
    match decide_recovery(&refs) {
        RecoveryDecision::Done => Ok(log.close(entry, OpResult::Moved)),
        RecoveryDecision::Failed(refs) => Ok(log.close(entry, OpResult::NotMoved {
            refs: refs.into_iter().map(|(m, actual)| (m.refname, actual)).collect(),
        })),
        RecoveryDecision::Mixed(refs) => Err(OplogError::Mixed {
            op_id: entry.record.op_id, key: entry.record.key, refs,
        }),
    }
}
