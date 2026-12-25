// codechi:test zut

use std::path::{Path, PathBuf};
use std::time::Duration;

use git_memory::GitMemory;
use wuji_api::{LogOps, PidProbe};
use wuji_types::{
    ApplyOutcome, ChangeId, ChangeIdError, FolderError, HeldLockError, IntentClose, LockError, LockName, LockRecord,
    LockWait, MarkedLog, MarkedRecord, Oid, Op, OpCaller, OpLog, OpRecord, OplogError, ProtectedRef, RecoverStopped,
    RefMove, RemoteIntentOutcome, RenameError, ValuedLog, ValuedOutcome,
};

use super::move_folder_with_receipts;

const NO_WAIT: LockWait<'static> = LockWait {
    bound: Duration::ZERO,
    notify: &|_, _| {},
};

struct NoLock;

impl LogOps for NoLock {
    fn apply(&self, _: &Op) -> Result<ApplyOutcome, OplogError> {
        panic!("unsaved work must be refused before applying")
    }
    fn apply_with_values(
        &self,
        _: &Op,
        _: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError> {
        unimplemented!()
    }
    fn apply_protected(&self, _: &Op, _: &[ProtectedRef]) -> Result<ApplyOutcome, OplogError> {
        unimplemented!()
    }
    fn apply_protected_with_values(
        &self,
        _: &Op,
        _: &[ProtectedRef],
        _: &[(String, String)],
    ) -> Result<ValuedOutcome, OplogError> {
        unimplemented!()
    }
    fn apply_protected_with_step<S>(
        &self,
        _: &Op,
        _: &[ProtectedRef],
        _: &[(String, String)],
        _: S,
    ) -> Result<ValuedOutcome, OplogError>
    where
        S: FnOnce() -> Result<(), OplogError>,
    {
        unimplemented!()
    }
    fn recover(&self) -> Result<Vec<OpRecord>, RecoverStopped> {
        unimplemented!()
    }
    fn with_lock_waiting<T, E, W>(
        &self,
        _: &LockName,
        _: &str,
        _: Duration,
        _: W,
    ) -> Result<T, HeldLockError<E>>
    where
        W: FnOnce() -> Result<T, E>,
    {
        panic!("unsaved work must be refused before locking")
    }
    fn with_lock_notifying<T, E, N, W>(
        &self,
        _: &LockName,
        _: &str,
        _: Duration,
        _: N,
        _: W,
    ) -> Result<T, HeldLockError<E>>
    where
        N: FnOnce(&LockRecord),
        W: FnOnce() -> Result<T, E>,
    {
        panic!("the lock was taken before the unsaved refusal")
    }
    fn open_intent(&self, _: &str) -> Result<Option<Vec<RefMove>>, OplogError> {
        unimplemented!()
    }
    fn read_op_log(&self) -> Result<OpLog, OplogError> {
        unimplemented!()
    }
    fn read_valued_log(&self) -> Result<ValuedLog, OplogError> {
        unimplemented!()
    }
    fn new_op_id(&self) -> String {
        unimplemented!()
    }
    fn new_change_id(&self) -> Result<ChangeId, ChangeIdError> {
        unimplemented!()
    }
    fn unix_now(&self) -> u64 {
        unimplemented!()
    }
    fn pids(&self) -> &dyn PidProbe {
        unimplemented!()
    }
    fn with_lock<T, E, W>(&self, _: &LockName, _: &str, _: W) -> Result<T, HeldLockError<E>>
    where
        W: FnOnce() -> Result<T, E>,
    {
        panic!("unsaved work must be refused before locking")
    }
    fn open_remote_intent(&self, _: &Op, _: &str) -> Result<RemoteIntentOutcome, OplogError> {
        unimplemented!()
    }
    fn close_intent(&self, _: &str, _: IntentClose) -> Result<MarkedRecord, OplogError> {
        unimplemented!()
    }
    fn read_marked_log(&self) -> Result<MarkedLog, OplogError> {
        unimplemented!()
    }
    fn host_name(&self) -> Result<String, LockError> {
        unimplemented!()
    }
    fn undo(&self, _: &[String], _: &OpCaller, _: &[ProtectedRef]) -> Result<ApplyOutcome, OplogError> {
        unimplemented!()
    }
    fn restore(&self, _: &str, _: &[String], _: &OpCaller, _: &[ProtectedRef]) -> Result<ApplyOutcome, OplogError> {
        unimplemented!()
    }
    fn check_restore_ref_names(&self, _: &[String]) -> Result<(), OplogError> {
        unimplemented!()
    }
    fn read_ref_value(&self, _: &str) -> Result<Option<Oid>, OplogError> {
        unimplemented!()
    }
    fn move_old_refs(&self, _: &str) -> Result<Option<ApplyOutcome>, RenameError> {
        unimplemented!()
    }
    fn lock_path(&self, _: &LockName) -> Result<PathBuf, LockError> {
        unimplemented!()
    }
    fn clear_dead_locks(&self, _: &[LockName]) -> Result<Vec<String>, LockError> {
        unimplemented!()
    }
}

#[test]
fn unsaved_work_is_refused_as_not_saved() {
    let git = GitMemory::new("/nonexistent/wuji-rf4");
    let folder = Path::new("/nonexistent/wuji-rf4/folder");
    let old = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let new = Oid::parse("fedcba9876543210fedcba9876543210fedcba98").unwrap();
    match move_folder_with_receipts(
        &git,
        &NoLock,
        folder,
        &old,
        &new,
        false,
        "agent-a",
        None,
        &|_| false,
        NO_WAIT,
    ) {
        Err(FolderError::NotSaved { path }) => {
            assert_eq!(path, PathBuf::from("/nonexistent/wuji-rf4/folder"));
        }
        other => panic!("expected NotSaved, got {other:?}"),
    }
}

#[test]
fn unsaved_work_with_an_index_tree_is_refused_as_not_saved() {
    let git = GitMemory::new("/nonexistent/wuji-rf4b");
    let folder = Path::new("/nonexistent/wuji-rf4b/folder");
    let old = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let new = Oid::parse("fedcba9876543210fedcba9876543210fedcba98").unwrap();
    let tree = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    match move_folder_with_receipts(
        &git,
        &NoLock,
        folder,
        &old,
        &new,
        false,
        "agent-a",
        Some(&tree),
        &|_| false,
        NO_WAIT,
    ) {
        Err(FolderError::NotSaved { path }) => {
            assert_eq!(path, PathBuf::from("/nonexistent/wuji-rf4b/folder"));
        }
        other => panic!("expected NotSaved, got {other:?}"),
    }
}
