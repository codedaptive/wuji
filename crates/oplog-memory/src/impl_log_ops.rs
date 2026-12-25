use crate::{
    apply_core::apply_core, check_restore_ref_names::check_restore_ref_names,
    clear_dead_locks::clear_dead_locks, close_intent::close_intent, live_pids::LivePids,
    lock_notifying::lock_notifying, move_old_refs::move_old_refs, new_change_id::new_change_id,
    open_intent::open_intent, open_remote_intent::open_remote_intent, read_op_log::read_op_log,
    read_valued_log::read_valued_log, recover::recover, restore::restore, undo::undo, LogMemory,
};
use std::{path::PathBuf, time::Duration};
use wuji_api::{GitHistory, GitRefs, LogOps, PidProbe};
use wuji_types::{
    ApplyOutcome, ChangeId, ChangeIdError, HeldLockError, IntentClose, LockError, LockName, LockRecord,
    MarkedLog, MarkedRecord, Oid, Op, OpCaller, OpLog, OpRecord, OplogError, ProtectedRef, RefMove,
    RemoteIntentOutcome, RenameError, ValuedLog, ValuedOutcome,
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
        open_intent(self, op_id)
    }

    fn read_op_log(&self) -> Result<OpLog, OplogError> {
        read_op_log(self)
    }

    fn read_valued_log(&self) -> Result<ValuedLog, OplogError> {
        read_valued_log(self)
    }

    fn new_op_id(&self) -> String {
        let mut state = self.lock();
        state.counter += 1;
        format!("memory-op-{}", state.counter)
    }

    fn new_change_id(&self) -> Result<ChangeId, ChangeIdError> {
        new_change_id(self)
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

    fn undo(
        &self, scope: &[String], caller: &OpCaller, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError> {
        undo(self, scope, caller, protected)
    }

    fn restore(
        &self, op_id: &str, refs: &[String], caller: &OpCaller, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError> {
        restore(self, op_id, refs, caller, protected)
    }

    fn check_restore_ref_names(&self, refs: &[String]) -> Result<(), OplogError> {
        check_restore_ref_names(self.git, refs)
    }

    fn read_ref_value(&self, refname: &str) -> Result<Option<Oid>, OplogError> {
        self.git.read_ref(refname).map_err(OplogError::Git)
    }

    fn move_old_refs(&self, _: &str) -> Result<Option<ApplyOutcome>, RenameError> {
        move_old_refs(self)
    }

    fn lock_path(&self, name: &LockName) -> Result<PathBuf, LockError> {
        Ok(PathBuf::from(wuji_types::lock_file_name(name)?))
    }

    fn clear_dead_locks(&self, held: &[LockName]) -> Result<Vec<String>, LockError> {
        clear_dead_locks(self, held)
    }
}
