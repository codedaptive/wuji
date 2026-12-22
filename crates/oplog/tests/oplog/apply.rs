// codechi:test zut
use crate::support::StandIns;
use oplog::{apply_in, new_op_id_in, read_op_log_in, ApplyOutcome, Op, OpPhase, OpResult, OplogError, RefMove};
use oplog_memory::Failure;
use std::time::Duration;
use wuji_api::GitRefs;
use wuji_types::{Oid, OperationLabel};

pub const NAME: &str = "refs/heads/main";

pub fn test_op(id: &str, actor: &str, moves: Vec<RefMove>) -> Op {
    Op {
        op_id: id.into(), key: format!("key:{id}"), kind: "join".into(), actor: actor.into(),
        reason: "update".into(), at: 100, moves,
    }
}

pub fn movement(name: &str, old: Option<&Oid>, new: &Oid) -> Op {
    test_op("move", "agent", vec![RefMove { refname: name.into(), old: old.cloned(), new: new.clone() }])
}

pub fn write_error() -> OplogError {
    OplogError::Io { path: "oplog.jsonl".into(), source: std::io::Error::other("full") }
}

#[test]
fn apply_persists_intent_then_done_and_same_key_moves_only_once() {
    let f = StandIns::new();
    let store = f.memory.store();
    let root = f.commit(&[], "root");
    let tip = f.commit(std::slice::from_ref(&root), "tip");
    f.set_ref(NAME, &root);
    let mut op = movement(NAME, Some(&root), &tip);
    op.moves.push(RefMove { refname: "refs/x".into(), old: None, new: root.clone() });
    let ApplyOutcome::Done(done) = apply_in(&f.git, store, &op).unwrap() else { panic!() };
    assert_eq!(f.git.read_ref(NAME).unwrap(), Some(tip));
    assert_eq!(f.git.read_ref("refs/x").unwrap(), Some(root));
    let log = read_op_log_in(store).unwrap();
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0].phase, OpPhase::Intent);
    assert_eq!(log.records[0].moves, op.moves);
    assert_eq!(done.phase, OpPhase::Done);
    assert_eq!(done.result, Some(OpResult::Moved));
    assert_eq!(done.at, 1_767_225_600);
    assert_eq!(log.records[1], done);
    let bytes = f.memory.log_bytes();
    op.op_id = "retry".into();
    assert_eq!(apply_in(&f.git, store, &op).unwrap(), ApplyOutcome::Repeated(done));
    assert_eq!(f.memory.log_bytes(), bytes);
    assert_eq!(f.git.labels(), [OperationLabel { name: "WUJI_OP".into(), value: "move".into() }]);
}

#[test]
fn stale_apply_moves_nothing_and_records_ref_and_actual_value() {
    for present in [false, true] {
        let f = StandIns::new();
        let root = f.commit(&[], "root");
        let tip = f.commit(&[], "tip");
        if present { f.set_ref(NAME, &tip); }
        let mut op = movement("refs/x", None, &root);
        op.moves.push(RefMove { refname: NAME.into(), old: Some(root), new: tip.clone() });
        let ApplyOutcome::Failed(r) = apply_in(&f.git, f.memory.store(), &op).unwrap() else { panic!() };
        assert_eq!(r.phase, OpPhase::Failed);
        assert_eq!(r.result, Some(OpResult::Stale { refname: NAME.into(), actual: present.then_some(tip.clone()) }));
        assert_eq!(read_op_log_in(f.memory.store()).unwrap().records[1], r);
        assert_eq!(f.git.read_ref("refs/x").unwrap(), None);
        assert_eq!(f.git.read_ref(NAME).unwrap(), present.then_some(tip));
    }
}

#[test]
fn writer_errors() {
    let f = StandIns::new();
    let store = f.memory.store();
    f.memory.fail_once(Failure::Append(write_error()));
    let op = movement(NAME, None, &f.commit(&[], "root"));
    assert!(matches!(apply_in(&f.git, store, &op), Err(OplogError::Io { .. })));
    assert_eq!(f.memory.log_bytes(), None);
    let missing = Oid::parse(&"a".repeat(40)).unwrap();
    assert!(matches!(apply_in(&f.git, store, &movement(NAME, None, &missing)), Err(OplogError::Git(_))));
    assert_eq!(f.git.read_ref(NAME).unwrap(), None);
    assert_eq!(read_op_log_in(store).unwrap().records.iter().map(|r| r.phase).collect::<Vec<_>>(), [OpPhase::Intent]);
    assert!(f.memory.lock_files().is_empty());
}

#[test]
fn ids() {
    let f = StandIns::new();
    for (clock, pid, prefix) in [(0, 1, "0-1-"), (255, 42, "ff-2a-")] {
        f.memory.set_clock_times(clock, Duration::ZERO);
        f.memory.set_pid(pid);
        let first = new_op_id_in(f.memory.store());
        assert!(first.starts_with(prefix));
        assert_ne!(first, new_op_id_in(f.memory.store()));
    }
}
