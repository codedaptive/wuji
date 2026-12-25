use crate::PidProbe;
use std::path::PathBuf;
use std::time::Duration;
use wuji_types::{
    ApplyOutcome, ChangeId, ChangeIdError, HeldLockError, IntentClose, LockError, LockName, LockRecord,
    MarkedLog, MarkedRecord, Oid, Op, OpCaller, OpLog, OpRecord, OplogError, ProtectedRef, RecoverStopped,
    RefMove, RemoteIntentOutcome, RenameError, ValuedLog, ValuedOutcome,
};

pub trait LogOps {
    fn apply(&self, op: &Op) -> Result<ApplyOutcome, OplogError>;
    fn apply_with_values(
        &self, op: &Op, values: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError>;
    fn apply_protected(
        &self, op: &Op, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError>;
    fn apply_protected_with_values(
        &self, op: &Op, protected: &[ProtectedRef], values: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError>;
    fn apply_protected_with_step<S>(
        &self, op: &Op, protected: &[ProtectedRef], values: &[(String, String)], step: S,
    ) -> Result<ValuedOutcome, OplogError>
    where
        Self: Sized,
        S: FnOnce() -> Result<(), OplogError>;
    fn recover(&self) -> Result<Vec<OpRecord>, RecoverStopped>;
    fn with_lock_waiting<T, E, W>(
        &self, name: &LockName, key: &str, wait: Duration, work: W,
    ) -> Result<T, HeldLockError<E>>
    where
        Self: Sized,
        W: FnOnce() -> Result<T, E>;
    fn with_lock_notifying<T, E, N, W>(
        &self, name: &LockName, key: &str, wait: Duration, notify: N, work: W,
    ) -> Result<T, HeldLockError<E>>
    where
        Self: Sized,
        N: FnOnce(&LockRecord),
        W: FnOnce() -> Result<T, E>;
    fn open_intent(&self, op_id: &str) -> Result<Option<Vec<RefMove>>, OplogError>;
    fn read_op_log(&self) -> Result<OpLog, OplogError>;
    fn read_valued_log(&self) -> Result<ValuedLog, OplogError>;
    fn new_op_id(&self) -> String;
    fn new_change_id(&self) -> Result<ChangeId, ChangeIdError>;
    fn unix_now(&self) -> u64;
    fn pids(&self) -> &dyn PidProbe;
    fn with_lock<T, E, W>(&self, name: &LockName, key: &str, work: W) -> Result<T, HeldLockError<E>>
    where
        Self: Sized,
        W: FnOnce() -> Result<T, E>;
    fn open_remote_intent(&self, op: &Op, remote: &str) -> Result<RemoteIntentOutcome, OplogError>;
    fn close_intent(&self, op_id: &str, close: IntentClose) -> Result<MarkedRecord, OplogError>;
    fn read_marked_log(&self) -> Result<MarkedLog, OplogError>;
    fn host_name(&self) -> Result<String, LockError>;
    fn undo(
        &self, scope: &[String], caller: &OpCaller, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError>;
    fn restore(
        &self, op_id: &str, refs: &[String], caller: &OpCaller, protected: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError>;
    fn check_restore_ref_names(&self, refs: &[String]) -> Result<(), OplogError>;
    fn read_ref_value(&self, refname: &str) -> Result<Option<Oid>, OplogError>;
    fn move_old_refs(&self, actor: &str) -> Result<Option<ApplyOutcome>, RenameError>;
    fn lock_path(&self, name: &LockName) -> Result<PathBuf, LockError>;
    fn clear_dead_locks(&self, held: &[LockName]) -> Result<Vec<String>, LockError>;
}
