use crate::{apply_core::apply_core, live_pids::LivePids, recover::recover, LogMemory};
use std::time::Duration;
use wuji_api::{GitHistory, GitRefs, LogOps, PidProbe};
use wuji_types::{
    ApplyOutcome, ChangeId, ChangeIdError, HeldLockError, LockError, LockName, LockRecord, Op,
    OpLog, OpPhase, OpRecord, OplogError, ProtectedRef, RefMove, ValuedLog, ValuedOutcome,
};

impl<G: ?Sized + GitRefs + GitHistory> LogOps for LogMemory<'_, G> {
    fn apply(&self, op: &Op) -> Result<ApplyOutcome, OplogError> {
        Ok(apply_core(self, "apply", op, &[], &[], || Ok(()))?.outcome)
    }

    fn apply_with_values(
        &self, op: &Op, values: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError> {
        apply_core(self, "apply_with_values", op, &[], values, || Ok(()))
    }

    fn apply_protected(
        &self, op: &Op, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError> {
        Ok(apply_core(self, "apply_protected", op, protected, &[], || Ok(()))?.outcome)
    }

    fn apply_protected_with_values(
        &self, op: &Op, protected: &[ProtectedRef], values: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError> {
        apply_core(self, "apply_protected_with_values", op, protected, values, || Ok(()))
    }

    fn apply_protected_with_step<S>(
        &self, op: &Op, protected: &[ProtectedRef], values: &[(String, String)], step: S,
    ) -> Result<ValuedOutcome, OplogError>
    where S: FnOnce() -> Result<(), OplogError> {
        apply_core(self, "apply_protected_with_step", op, protected, values, step)
    }

    fn recover(&self) -> Result<Vec<OpRecord>, OplogError> {
        recover(self)
    }

    fn with_lock_waiting<T, E, W>(
        &self, name: &LockName, key: &str, wait: Duration, work: W,
    ) -> Result<T, HeldLockError<E>>
    where W: FnOnce() -> Result<T, E> {
        self.with_lock_notifying(name, key, wait, |_| {}, work)
    }

    fn with_lock_notifying<T, E, N, W>(
        &self, name: &LockName, key: &str, wait: Duration, notify: N, work: W,
    ) -> Result<T, HeldLockError<E>>
    where N: FnOnce(&LockRecord), W: FnOnce() -> Result<T, E> {
        let path = wuji_types::lock_file_name(name).map_err(HeldLockError::Lock)?;
        let mut state = self.lock();
        if let Some((_, holder)) = state.locks.iter().find(|(held, _)| held == name) {
            let holder = holder.clone();
            drop(state);
            if wuji_types::lock_wait_bound(name, wait).is_some_and(|bound| bound > Duration::ZERO) {
                notify(&holder);
            }
            return Err(HeldLockError::Lock(LockError::Held {
                path: path.into(), holder, removed_guards: vec![],
            }));
        }
        let holder = LockRecord {
            pid: 1, host: "memory".into(), key: key.into(), since: state.seconds, start: None,
        };
        state.locks.push((name.clone(), holder));
        drop(state);
        let result = work().map_err(HeldLockError::Work);
        let mut state = self.lock();
        let fault = state.release_fault.take();
        if matches!(fault, None | Some(LockError::NotOurs { holder: None, .. })) {
            state.locks.retain(|(held, _)| held != name);
        }
        drop(state);
        let released = fault.map_or(Ok(()), |error| Err(HeldLockError::Lock(error)));
        let value = result?;
        released.map(|()| value)
    }

    fn open_intent(&self, op_id: &str) -> Result<Option<Vec<RefMove>>, OplogError> {
        self.check_failure("open_intent")?;
        Ok(self.lock().records.iter().rev().find(|entry| entry.record.op_id == op_id)
            .filter(|entry| entry.record.phase == OpPhase::Intent)
            .map(|entry| entry.record.moves.clone()))
    }

    fn read_op_log(&self) -> Result<OpLog, OplogError> {
        self.check_failure("read_op_log")?;
        Ok(OpLog {
            records: self.lock().records.iter().map(|entry| entry.record.clone()).collect(),
            torn_lines: vec![],
        })
    }

    fn read_valued_log(&self) -> Result<ValuedLog, OplogError> {
        self.check_failure("read_valued_log")?;
        Ok(ValuedLog { records: self.lock().records.clone(), torn_lines: vec![] })
    }

    fn new_op_id(&self) -> String {
        let mut state = self.lock();
        state.counter += 1;
        format!("memory-op-{}", state.counter)
    }

    fn new_change_id(&self) -> Result<ChangeId, ChangeIdError> {
        let mut state = self.lock();
        state.counter += 1;
        Ok(ChangeId::from_bytes(state.counter.to_be_bytes()))
    }

    fn unix_now(&self) -> u64 {
        self.lock().seconds
    }

    fn pids(&self) -> &dyn PidProbe {
        &LivePids
    }
}
