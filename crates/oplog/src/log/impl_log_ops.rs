use super::Log;
use std::path::PathBuf;
use std::time::Duration;
use wuji_api::{GitHistory, GitObjects, GitRefs, LogOps, PidProbe};
use wuji_types::{
    ApplyOutcome, ChangeId, ChangeIdError, HeldLockError, IntentClose, LockError, LockName, LockRecord,
    MarkedLog, MarkedRecord, Oid, Op, OpCaller, OpLog, OpRecord, OplogError, ProtectedRef, RecoverStopped,
    RefMove, RemoteIntentOutcome, RenameError, ValuedLog, ValuedOutcome,
};

impl<G: ?Sized + GitRefs + GitHistory + GitObjects> LogOps for Log<'_, G> {
    fn apply(&self, op: &Op) -> Result<ApplyOutcome, OplogError> {
        crate::apply_in(self.git, self.store, op)
    }

    fn apply_with_values(
        &self, op: &Op, values: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError> {
        crate::apply_with_values_in(self.git, self.store, op, values)
    }

    fn apply_protected(
        &self, op: &Op, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError> {
        crate::apply_protected_in(self.git, self.store, op, protected)
    }

    fn apply_protected_with_values(
        &self, op: &Op, protected: &[ProtectedRef], values: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError> {
        crate::apply_protected_with_values_in(self.git, self.store, op, protected, values)
    }

    fn apply_protected_with_step<S>(
        &self, op: &Op, protected: &[ProtectedRef], values: &[(String, String)], step: S,
    ) -> Result<ValuedOutcome, OplogError>
    where
        S: FnOnce() -> Result<(), OplogError>,
    {
        crate::apply_protected_with_step_in(self.git, self.store, op, protected, values, step)
    }

    fn recover(&self) -> Result<Vec<OpRecord>, RecoverStopped> {
        crate::recover_in(self.git, self.store)
    }

    fn with_lock_waiting<T, E, W>(
        &self, name: &LockName, key: &str, wait: Duration, work: W,
    ) -> Result<T, HeldLockError<E>>
    where
        W: FnOnce() -> Result<T, E>,
    {
        crate::with_lock_waiting_in(self.git, self.store, name, key, wait, work)
    }

    fn with_lock_notifying<T, E, N, W>(
        &self, name: &LockName, key: &str, wait: Duration, notify: N, work: W,
    ) -> Result<T, HeldLockError<E>>
    where
        N: FnOnce(&LockRecord),
        W: FnOnce() -> Result<T, E>,
    {
        crate::with_lock_notifying_in(self.store, name, key, wait, notify, work)
    }

    fn open_intent(&self, op_id: &str) -> Result<Option<Vec<RefMove>>, OplogError> {
        crate::open_intent_in(self.store, op_id)
    }

    fn read_op_log(&self) -> Result<OpLog, OplogError> {
        crate::read_op_log_in(self.store)
    }

    fn read_valued_log(&self) -> Result<ValuedLog, OplogError> {
        crate::read_valued_log_in(self.store)
    }

    fn new_op_id(&self) -> String {
        crate::new_op_id_in(self.store)
    }

    fn new_change_id(&self) -> Result<ChangeId, ChangeIdError> {
        crate::new_change_id_in(self.store)
    }

    fn unix_now(&self) -> u64 {
        crate::store::unix_seconds(self.store)
    }

    fn pids(&self) -> &dyn PidProbe {
        self.store.pids
    }

    fn with_lock<T, E, W>(&self, name: &LockName, key: &str, work: W) -> Result<T, HeldLockError<E>>
    where
        W: FnOnce() -> Result<T, E>,
    {
        crate::with_lock_in(self.git, self.store, name, key, work)
    }

    fn open_remote_intent(&self, op: &Op, remote: &str) -> Result<RemoteIntentOutcome, OplogError> {
        crate::open_remote_intent_in(self.git, self.store, op, remote)
    }

    fn close_intent(&self, op_id: &str, close: IntentClose) -> Result<MarkedRecord, OplogError> {
        crate::close_intent_in(self.store, op_id, close)
    }

    fn read_marked_log(&self) -> Result<MarkedLog, OplogError> {
        crate::read_marked_log_in(self.store)
    }

    fn host_name(&self) -> Result<String, LockError> {
        self.store.process.host_name()
    }

    fn undo(
        &self, scope: &[String], caller: &OpCaller, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError> {
        crate::undo_in(self.git, self.store, scope, caller, protected)
    }

    fn restore(
        &self, op_id: &str, refs: &[String], caller: &OpCaller, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError> {
        crate::restore_in(self.git, self.store, op_id, refs, caller, protected)
    }

    fn check_restore_ref_names(&self, refs: &[String]) -> Result<(), OplogError> {
        wuji_api::check_restore_ref_names(self.git, refs)
    }

    fn read_ref_value(&self, refname: &str) -> Result<Option<Oid>, OplogError> {
        wuji_api::read_ref_value(self.git, refname)
    }

    fn move_old_refs(&self, actor: &str) -> Result<Option<ApplyOutcome>, RenameError> {
        crate::move_old_refs_in(self.git, self.store, actor)
    }

    fn lock_path(&self, name: &LockName) -> Result<PathBuf, LockError> {
        crate::lock_path_in(self.store, name)
    }

    fn clear_dead_locks(&self, held: &[LockName]) -> Result<Vec<String>, LockError> {
        crate::clear_dead_locks_in(self.store, held)
    }
}
