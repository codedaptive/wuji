use crate::{intent::intent, LogMemory};
use std::time::Duration;
use wuji_api::{GitHistory, GitRefs, LogOps};
use wuji_types::{
    ApplyOutcome, HeldLockError, LockName, Op, OpPhase, OpResult, OplogError, ProtectedRef,
    RefMove, RefUpdate, UpdateRefsOutcome, ValuedOutcome,
};

pub(crate) fn apply_core<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, method: &str, op: &Op, protected: &[ProtectedRef],
    values: &[(String, String)], step: impl FnOnce() -> Result<(), OplogError>,
) -> Result<ValuedOutcome, OplogError> {
    log.check_failure(method)?;
    log.with_lock_waiting(&LockName::Oplog, &op.key, Duration::ZERO, || {
        let done = log.lock().records.iter().rev().find(|entry| {
            entry.record.key == op.key && entry.record.phase == OpPhase::Done
        }).cloned();
        if let Some(entry) = done {
            return Ok(ValuedOutcome {
                outcome: ApplyOutcome::Repeated(entry.record), values: entry.values,
            });
        }
        check_protected(log.git, &op.moves, protected)?;
        let entry = intent(op, values);
        log.lock().records.push(entry.clone());
        if let Err(error) = step() {
            log.close(entry, OpResult::StepRefused { why: error.to_string() });
            return Err(error);
        }
        let result = move_refs(log.git, &op.moves)?;
        let outcome = match result {
            OpResult::Moved => ApplyOutcome::Done(log.close(entry, result)),
            _ => ApplyOutcome::Failed(log.close(entry, result)),
        };
        Ok(ValuedOutcome { outcome, values: values.to_vec() })
    }).map_err(|error| match error {
        HeldLockError::Lock(error) => OplogError::Lock(error),
        HeldLockError::Work(error) | HeldLockError::Oplog(error) => error,
    })
}

fn check_protected<G: ?Sized + GitRefs + GitHistory>(
    git: &G, moves: &[RefMove], protected: &[ProtectedRef],
) -> Result<(), OplogError> {
    for m in moves {
        let Some(guard) = protected.iter().find(|p| p.refname == m.refname) else { continue };
        let current = git.read_ref(&m.refname).map_err(OplogError::Git)?;
        let refused = match &current {
            _ if m.new.is_zero() => true,
            Some(tip) if tip != &m.new => git.merge_base(tip, &m.new).map_err(OplogError::Git)? != current,
            _ => false,
        };
        if refused {
            return Err(OplogError::Protected {
                refname: m.refname.clone(), current, new: m.new.clone(), by: guard.by.clone(),
            });
        }
    }
    Ok(())
}

fn move_refs(git: &(impl GitRefs + ?Sized), moves: &[RefMove]) -> Result<OpResult, OplogError> {
    let mut updates = Vec::with_capacity(moves.len());
    for m in moves {
        let actual = git.read_ref(&m.refname).map_err(OplogError::Git)?;
        if actual != m.old {
            return Ok(OpResult::Stale { refname: m.refname.clone(), actual });
        }
        updates.push(RefUpdate { refname: m.refname.clone(), old: m.old.clone(), new: m.new.clone() });
    }
    match git.update_refs(&updates).map_err(OplogError::Git)? {
        UpdateRefsOutcome::Updated => Ok(OpResult::Moved),
        UpdateRefsOutcome::Stale { refname } => {
            let actual = git.read_ref(&refname).map_err(OplogError::Git)?;
            Ok(OpResult::Stale { refname, actual })
        }
    }
}
