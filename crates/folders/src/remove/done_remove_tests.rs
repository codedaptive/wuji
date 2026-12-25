// codechi:test zut

use std::path::PathBuf;
use std::time::Duration;
use wuji_api::{LogOps, PidProbe};
use wuji_types::{
    ApplyOutcome, ChangeId, ChangeIdError, HeldLockError, IntentClose, LockError, LockName,
    LockRecord, MarkedLog, MarkedRecord, Oid, Op, OpCaller, OpLog, OpPhase, OpRecord,
    OplogError, ProtectedRef, RecoverStopped, RefMove, RemoteIntentOutcome, RenameError, ValuedLog,
    ValuedOutcome, ValuedRecord,
};

use super::{done_remove, remove_key};

struct MarkedLogOnly {
    marked: Vec<MarkedRecord>,
}

impl LogOps for MarkedLogOnly {
    fn apply(&self, _: &Op) -> Result<ApplyOutcome, OplogError> { unimplemented!() }
    fn apply_with_values(&self, _: &Op, _: &[(String, String)]) -> Result<ValuedOutcome, OplogError> { unimplemented!() }
    fn apply_protected(&self, _: &Op, _: &[ProtectedRef]) -> Result<ApplyOutcome, OplogError> { unimplemented!() }
    fn apply_protected_with_values(&self, _: &Op, _: &[ProtectedRef], _: &[(String, String)]) -> Result<ValuedOutcome, OplogError> { unimplemented!() }
    fn apply_protected_with_step<S>(&self, _: &Op, _: &[ProtectedRef], _: &[(String, String)], _: S) -> Result<ValuedOutcome, OplogError>
    where S: FnOnce() -> Result<(), OplogError> { unimplemented!() }
    fn recover(&self) -> Result<Vec<OpRecord>, RecoverStopped> { unimplemented!() }
    fn with_lock_waiting<T, E, W>(&self, _: &LockName, _: &str, _: Duration, _: W) -> Result<T, HeldLockError<E>>
    where W: FnOnce() -> Result<T, E> { unimplemented!() }
    fn with_lock_notifying<T, E, N, W>(&self, _: &LockName, _: &str, _: Duration, _: N, _: W) -> Result<T, HeldLockError<E>>
    where N: FnOnce(&LockRecord), W: FnOnce() -> Result<T, E> { unimplemented!() }
    fn open_intent(&self, _: &str) -> Result<Option<Vec<RefMove>>, OplogError> { unimplemented!() }
    fn read_op_log(&self) -> Result<OpLog, OplogError> { unimplemented!() }
    fn read_valued_log(&self) -> Result<ValuedLog, OplogError> {
        Ok(ValuedLog {
            records: self.marked.iter().map(|entry| ValuedRecord {
                record: entry.record.clone(),
                values: entry.values.clone(),
            }).collect(),
            torn_lines: vec![],
        })
    }
    fn new_op_id(&self) -> String { unimplemented!() }
    fn new_change_id(&self) -> Result<ChangeId, ChangeIdError> { unimplemented!() }
    fn unix_now(&self) -> u64 { unimplemented!() }
    fn pids(&self) -> &dyn PidProbe { unimplemented!() }
    fn with_lock<T, E, W>(&self, _: &LockName, _: &str, _: W) -> Result<T, HeldLockError<E>>
    where W: FnOnce() -> Result<T, E> { unimplemented!() }
    fn open_remote_intent(&self, _: &Op, _: &str) -> Result<RemoteIntentOutcome, OplogError> { unimplemented!() }
    fn close_intent(&self, _: &str, _: IntentClose) -> Result<MarkedRecord, OplogError> { unimplemented!() }
    fn read_marked_log(&self) -> Result<MarkedLog, OplogError> {
        Ok(MarkedLog { records: self.marked.clone(), torn_lines: vec![] })
    }
    fn host_name(&self) -> Result<String, LockError> { unimplemented!() }
    fn undo(&self, _: &[String], _: &OpCaller, _: &[ProtectedRef]) -> Result<ApplyOutcome, OplogError> { unimplemented!() }
    fn restore(&self, _: &str, _: &[String], _: &OpCaller, _: &[ProtectedRef]) -> Result<ApplyOutcome, OplogError> { unimplemented!() }
    fn check_restore_ref_names(&self, _: &[String]) -> Result<(), OplogError> { unimplemented!() }
    fn read_ref_value(&self, _: &str) -> Result<Option<Oid>, OplogError> { unimplemented!() }
    fn move_old_refs(&self, _: &str) -> Result<Option<ApplyOutcome>, RenameError> { unimplemented!() }
    fn lock_path(&self, _: &LockName) -> Result<PathBuf, LockError> { unimplemented!() }
    fn clear_dead_locks(&self, _: &[LockName]) -> Result<Vec<String>, LockError> { unimplemented!() }
}

#[test]
fn done_remove_cases() {
    let tip = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let key = remove_key("refs/heads/zone/x", &tip);
    let record = |id: &str, key: &str, phase: OpPhase, remote: Option<&str>| MarkedRecord {
        record: OpRecord {
            op_id: id.into(), key: key.into(), kind: "remove".into(), actor: "agent".into(),
            reason: "remove folder".into(), at: 1, phase, moves: vec![], result: None,
        },
        values: vec![], remote: remote.map(str::to_owned),
    };
    for (name, marked, expected) in [
        ("remote done before local done", vec![
            record("remote-op", &key, OpPhase::Done, Some("origin")),
            record("local-op", &key, OpPhase::Done, None),
        ], Some("local-op")),
        ("local intent", vec![record("intent-op", &key, OpPhase::Intent, None)], None),
        ("different key", vec![record("other-op", "other-key", OpPhase::Done, None)], None),
    ] {
        let result = done_remove(&MarkedLogOnly { marked }, &key).unwrap();
        assert_eq!(result.as_ref().map(|entry| entry.record.op_id.as_str()), expected, "{name}");
    }
}
