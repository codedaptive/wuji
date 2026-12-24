use crate::{test_git::test_git, test_op::test_op, LogMemory};
use std::path::Path;
use std::time::Duration;
use wuji_api::LogOps;
use wuji_types::{HeldLockError, IntentClose, LockError, LockName, OpPhase, OpResult, OplogError};

fn check_held(name: LockName, wait: Duration, file: &str, expected: &[&str]) {
    let git = test_git();
    let log = LogMemory::new(&git);
    let mut notified = Vec::new();
    let result = log.with_lock_waiting(&name, "first", Duration::ZERO, || {
        let busy = log.with_lock_notifying(&name, "second", wait,
            |holder| notified.push(holder.key.clone()), || -> Result<(), ()> { panic!() });
        let Err(HeldLockError::Lock(LockError::Held { path, holder, removed_guards })) = busy else {
            panic!("expected a held lock");
        };
        assert_eq!(path, Path::new(file));
        assert_eq!(holder.key, "first");
        assert!(removed_guards.is_empty());
        Err::<(), _>(17)
    });
    assert_eq!(notified, expected);
    assert!(matches!(result, Err(HeldLockError::Work(17))));
    assert!(log.with_lock_waiting(&name, "third", Duration::ZERO, || Ok::<_, ()>(())).is_ok());
}

#[test]
fn with_lock_notifying() {
    check_held(LockName::Oplog, Duration::ZERO, "oplog.lock", &["first"]);
}

#[test]
fn folders_zero_wait_does_not_notify() {
    check_held(LockName::Folders, Duration::ZERO, "folders.lock", &[]);
}

#[test]
fn folders_positive_wait_notifies() {
    check_held(LockName::Folders, Duration::from_secs(60), "folders.lock", &["first"]);
}

#[test]
fn join_positive_wait_notifies() {
    check_held(LockName::Join("z".into()), Duration::from_secs(60), "join-z.lock", &["first"]);
}

#[test]
fn folder_positive_wait_notifies() {
    check_held(LockName::Folder("f".into()), Duration::from_secs(60), "folder-f.lock", &["first"]);
}

#[test]
fn land_does_not_notify_and_names_its_file() {
    check_held(LockName::Land, Duration::from_secs(60), "land.lock", &[]);
}

#[test]
fn bad_folder_id_is_bad_name() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let result = log.with_lock_notifying(&LockName::Folder("a/b".into()), "first",
        Duration::from_secs(60), |_| panic!(), || -> Result<(), ()> { panic!() });
    assert!(matches!(result, Err(HeldLockError::Lock(LockError::BadName(id))) if id == "a/b"));
}

#[test]
fn close_intent() {
    let git = test_git();
    let op = test_op(&git);
    for (row, refs) in [
        ("missing ref", vec![("refs/heads/topic".into(), None)]),
        ("present ref", vec![("refs/heads/topic".into(), Some(op.moves[0].new.clone()))]),
    ] {
        let log = LogMemory::new(&git);
        log.set_unix_now(321);
        log.open_remote_intent(&op, "origin").unwrap();
        let answer = log.close_intent("op-1", IntentClose::Failed { refs: refs.clone() }).unwrap();
        assert_eq!(answer.record.phase, OpPhase::Failed, "{row}");
        assert_eq!(answer.record.result, Some(OpResult::NotMoved { refs }), "{row}");
        assert_eq!(answer.record.at, 321, "{row}");
        assert_eq!(answer.values, Vec::<(String, String)>::new(), "{row}");
        assert_eq!(answer.remote.as_deref(), Some("origin"), "{row}");
        assert_eq!(log.read_marked_log().unwrap().records.last(), Some(&answer), "{row}");
    }

    let log = LogMemory::new(&git);
    let result = log.close_intent("nope", IntentClose::Done);
    assert!(matches!(result, Err(OplogError::NotOpen { op_id }) if op_id == "nope"), "unknown op_id");
}

#[test]
fn read_marked_log() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let op_a = test_op(&git);
    let mut op_b = op_a.clone();
    op_b.op_id = "op-2".into();
    op_b.key = "other".into();
    log.set_open_intent(&op_a, &[("k".into(), "v".into())]);
    log.open_remote_intent(&op_b, "origin").unwrap();
    log.close_intent("op-2", IntentClose::Done).unwrap();

    let marked = log.read_marked_log().unwrap();
    assert_eq!(marked.records.len(), 3, "record count");
    for (row, record, op_id, phase, values, remote) in [
        ("unmarked intent", &marked.records[0], "op-1", OpPhase::Intent,
            vec![("k".into(), "v".into())], None),
        ("remote intent", &marked.records[1], "op-2", OpPhase::Intent,
            vec![], Some("origin")),
        ("remote done", &marked.records[2], "op-2", OpPhase::Done,
            vec![], Some("origin")),
    ] {
        assert_eq!(record.record.op_id, op_id, "{row}");
        assert_eq!(record.record.phase, phase, "{row}");
        assert_eq!(record.values, values, "{row}");
        assert_eq!(record.remote.as_deref(), remote, "{row}");
    }
    assert!(marked.torn_lines.is_empty(), "torn lines");
}
