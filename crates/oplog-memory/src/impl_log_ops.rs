use crate::{
    apply_core::apply_core, close_intent::close_intent, live_pids::LivePids,
    lock_notifying::lock_notifying, open_remote_intent::open_remote_intent, recover::recover,
    LogMemory,
};
use std::time::Duration;
use wuji_api::{GitHistory, GitRefs, LogOps, PidProbe};
use wuji_types::{
    ApplyOutcome, ChangeId, ChangeIdError, HeldLockError, IntentClose, LockError, LockName,
    LockRecord, MarkedLog, MarkedRecord, Op, OpLog, OpPhase, OpRecord, OplogError, ProtectedRef,
    RefMove, RemoteIntentOutcome, ValuedLog, ValuedOutcome, ValuedRecord,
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
        lock_notifying(self, name, key, wait, notify, work)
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
        Ok(ValuedLog {
            records: self.lock().records.iter().map(|entry| ValuedRecord {
                record: entry.record.clone(), values: entry.values.clone(),
            }).collect(),
            torn_lines: vec![],
        })
    }

    fn new_op_id(&self) -> String {
        let mut state = self.lock();
        state.counter += 1;
        format!("memory-op-{}", state.counter)
    }

    fn new_change_id(&self) -> Result<ChangeId, ChangeIdError> {
        let mut state = self.lock();
        if let Some(error) = state.change_id_fault.take() {
            return Err(error);
        }
        state.counter += 1;
        Ok(ChangeId::from_bytes(state.counter.to_be_bytes()))
    }

    fn unix_now(&self) -> u64 {
        self.lock().seconds
    }

    fn pids(&self) -> &dyn PidProbe {
        &LivePids
    }

    fn with_lock<T, E, W>(&self, name: &LockName, key: &str, work: W) -> Result<T, HeldLockError<E>>
    where W: FnOnce() -> Result<T, E> {
        self.with_lock_waiting(name, key, Duration::ZERO, work)
    }

    fn open_remote_intent(&self, op: &Op, remote: &str) -> Result<RemoteIntentOutcome, OplogError> {
        open_remote_intent(self, op, remote)
    }

    fn close_intent(&self, op_id: &str, close: IntentClose) -> Result<MarkedRecord, OplogError> {
        close_intent(self, op_id, close)
    }

    fn read_marked_log(&self) -> Result<MarkedLog, OplogError> {
        self.check_failure("read_marked_log")?;
        Ok(MarkedLog { records: self.lock().records.clone(), torn_lines: vec![] })
    }

    fn host_name(&self) -> Result<String, LockError> {
        Ok(self.lock().host.clone())
    }
}
