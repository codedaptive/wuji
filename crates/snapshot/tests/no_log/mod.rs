use std::path::PathBuf;
use std::time::Duration;
use wuji_api::{LogOps, PidProbe};
use wuji_types::{
    ApplyOutcome, ChangeId, ChangeIdError, HeldLockError, IntentClose, LockError, LockName, LockRecord,
    MarkedLog, MarkedRecord, Oid, Op, OpCaller, OpLog, OpRecord, OplogError, ProtectedRef, RefMove,
    RemoteIntentOutcome, RenameError, ValuedLog, ValuedOutcome,
};

pub(crate) struct NoLog;

impl LogOps for NoLog {
    fn apply(&self, _: &Op) -> Result<ApplyOutcome, OplogError> {
        panic!("NoLog::apply")
    }
    fn apply_with_values(&self, _: &Op, _: &[(String, String)]) -> Result<ValuedOutcome, OplogError> {
        panic!("NoLog::apply_with_values")
    }
    fn apply_protected(&self, _: &Op, _: &[ProtectedRef]) -> Result<ApplyOutcome, OplogError> {
        panic!("NoLog::apply_protected")
    }
    fn apply_protected_with_values(
        &self, _: &Op, _: &[ProtectedRef], _: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError> {
        panic!("NoLog::apply_protected_with_values")
    }
    fn apply_protected_with_step<S>(
        &self, _: &Op, _: &[ProtectedRef], _: &[(String, String)], _: S,
    ) -> Result<ValuedOutcome, OplogError>
    where
        S: FnOnce() -> Result<(), OplogError>,
    {
        panic!("NoLog::apply_protected_with_step")
    }
    fn recover(&self) -> Result<Vec<OpRecord>, OplogError> {
        panic!("NoLog::recover")
    }
    fn with_lock_waiting<T, E, W>(
        &self, _: &LockName, _: &str, _: Duration, _: W,
    ) -> Result<T, HeldLockError<E>>
    where
        W: FnOnce() -> Result<T, E>,
    {
        panic!("NoLog::with_lock_waiting")
    }
    fn with_lock_notifying<T, E, N, W>(
        &self, _: &LockName, _: &str, _: Duration, _: N, _: W,
    ) -> Result<T, HeldLockError<E>>
    where
        N: FnOnce(&LockRecord),
        W: FnOnce() -> Result<T, E>,
    {
        panic!("NoLog::with_lock_notifying")
    }
    fn open_intent(&self, _: &str) -> Result<Option<Vec<RefMove>>, OplogError> {
        panic!("NoLog::open_intent")
    }
    fn read_op_log(&self) -> Result<OpLog, OplogError> {
        panic!("NoLog::read_op_log")
    }
    fn read_valued_log(&self) -> Result<ValuedLog, OplogError> {
        panic!("NoLog::read_valued_log")
    }
    fn new_op_id(&self) -> String {
        panic!("NoLog::new_op_id")
    }
    fn new_change_id(&self) -> Result<ChangeId, ChangeIdError> {
        panic!("NoLog::new_change_id")
    }
    fn unix_now(&self) -> u64 {
        panic!("NoLog::unix_now")
    }
    fn pids(&self) -> &dyn PidProbe {
        panic!("NoLog::pids")
    }
    fn with_lock<T, E, W>(&self, _: &LockName, _: &str, _: W) -> Result<T, HeldLockError<E>>
    where
        W: FnOnce() -> Result<T, E>,
    {
        panic!("NoLog::with_lock")
    }
    fn open_remote_intent(&self, _: &Op, _: &str) -> Result<RemoteIntentOutcome, OplogError> {
        panic!("NoLog::open_remote_intent")
    }
    fn close_intent(&self, _: &str, _: IntentClose) -> Result<MarkedRecord, OplogError> {
        panic!("NoLog::close_intent")
    }
    fn read_marked_log(&self) -> Result<MarkedLog, OplogError> {
        panic!("NoLog::read_marked_log")
    }
    fn host_name(&self) -> Result<String, LockError> {
        panic!("NoLog::host_name")
    }
    fn undo(&self, _: &[String], _: &OpCaller, _: &[ProtectedRef]) -> Result<ApplyOutcome, OplogError> {
        panic!("NoLog::undo")
    }
    fn restore(
        &self, _: &str, _: &[String], _: &OpCaller, _: &[ProtectedRef],
    ) -> Result<ApplyOutcome, OplogError> {
        panic!("NoLog::restore")
    }
    fn check_restore_ref_names(&self, _: &[String]) -> Result<(), OplogError> {
        panic!("NoLog::check_restore_ref_names")
    }
    fn read_ref_value(&self, _: &str) -> Result<Option<Oid>, OplogError> {
        panic!("NoLog::read_ref_value")
    }
    fn move_old_refs(&self, _: &str) -> Result<Option<ApplyOutcome>, RenameError> {
        panic!("NoLog::move_old_refs")
    }
    fn lock_path(&self, _: &LockName) -> Result<PathBuf, LockError> {
        panic!("NoLog::lock_path")
    }
    fn clear_dead_locks(&self, _: &[LockName]) -> Result<Vec<String>, LockError> {
        panic!("NoLog::clear_dead_locks")
    }
}
