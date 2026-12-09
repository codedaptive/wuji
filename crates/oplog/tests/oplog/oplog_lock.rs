use super::locks::holder;
use crate::support::{exiting_child, held_apply, operation, refs, Fixture};
use gitio::{Git, Oid};
use oplog::{
    acquire_lock, apply, apply_protected_with_step, decode_lock_record, oplog_path, read_op_log,
    recover, release_lock, ApplyOutcome, KillPidProbe, LockError, LockName, LockRecord, OpPhase,
    OplogError, PidProbe,
};
use std::fs;
use std::io::{Read, Write};
use std::time::Duration;

#[test]
fn recover_waits_for_a_held_apply_and_leaves_its_intent_to_its_writer() {
    let f = Fixture::new();
    let op = operation(&f.objects);
    let worker = held_apply(&f);
    let path = f.common.join("wuji/locks/oplog.lock");
    let log = read_op_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].phase, OpPhase::Intent);
    assert_eq!(log.records[0].op_id, op.op_id);
    assert_eq!(log.records[0].key, op.key);
    assert_eq!(log.records[0].moves, op.moves);
    assert_eq!(refs(&f), format!("refs/wuji/a {0}\nrefs/wuji/b {0}\n", f.objects[0]));
    let lock = decode_lock_record(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(lock.pid, worker.child.id());
    assert_eq!(lock.key, op.key);
    assert_eq!(lock.host, oplog::host_name().unwrap());

    std::thread::scope(|scope| {
        let (started, running) = std::sync::mpsc::channel();
        let git = &f.git;
        let common = &f.common;
        let recovery = scope.spawn(move || {
            started.send(()).unwrap();
            recover(git, common)
        });
        running.recv().unwrap();
        std::thread::sleep(Duration::from_millis(300));
        assert!(!recovery.is_finished(), "recover must wait for the active writer");
        assert!(worker.release().success());
        assert!(recovery.join().unwrap().unwrap().is_empty());
    });

    let log = read_op_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0].phase, OpPhase::Intent);
    assert_eq!(log.records[1].phase, OpPhase::Done);
    assert_eq!(log.records[0].op_id, op.op_id);
    assert_eq!(log.records[1].op_id, op.op_id);
    assert_eq!(refs(&f), format!("refs/wuji/a {0}\nrefs/wuji/b {0}\n", f.objects[1]));
    assert!(!path.exists());
}

#[test]
fn a_live_oplog_holder_past_the_bound_refuses_the_writer_naming_it() {
    let f = Fixture::new();
    let me = holder("held-oplog");
    let lock = acquire_lock(&f.common, &LockName::Oplog, &me, &KillPidProbe).unwrap();
    let error = apply(&f.git, &f.common, &operation(&f.objects)).unwrap_err();
    assert!(error.to_string().contains("held-oplog"));
    match error {
        OplogError::Lock(LockError::Held { holder, .. }) => assert_eq!(holder, me),
        other => panic!("expected held oplog lock: {other:?}"),
    }
    assert!(!oplog_path(&f.common).exists());
    assert_eq!(refs(&f), format!("refs/wuji/a {0}\nrefs/wuji/b {0}\n", f.objects[0]));
    release_lock(&lock).unwrap();
}

#[test]
fn a_dead_oplog_holder_is_taken_over_and_logged_before_the_writer() {
    let f = Fixture::new();
    let mut child = exiting_child();
    let dead_pid = child.id();
    assert!(child.wait().unwrap().success());
    assert!(!KillPidProbe.pid_alive(dead_pid));
    let old = LockRecord { pid: dead_pid, ..holder("dead-oplog") };
    let dir = f.common.join("wuji/locks");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("oplog.lock"), format!(
        "pid={}\nhost={}\nkey={}\nsince={}\n", old.pid, old.host, old.key, old.since,
    )).unwrap();
    let op = operation(&f.objects);
    let done = match apply(&f.git, &f.common, &op).unwrap() {
        ApplyOutcome::Done(record) => record,
        other => panic!("expected Done: {other:?}"),
    };
    let log = read_op_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 4);
    assert_eq!(log.records[0].phase, OpPhase::Intent);
    assert_eq!(log.records[1].phase, OpPhase::Done);
    assert_eq!(log.records[0].op_id, log.records[1].op_id);
    for record in &log.records[..2] {
        assert_eq!(record.kind, "lock-takeover");
        assert!(record.moves.is_empty());
        assert_eq!(record.actor, format!("{}@{}", std::process::id(), old.host));
        assert!(record.reason.contains(&dead_pid.to_string()));
        assert!(record.reason.contains(&old.host));
        assert!(record.reason.contains("dead-oplog"));
    }
    assert_eq!(log.records[2].phase, OpPhase::Intent);
    assert_eq!(log.records[2].op_id, op.op_id);
    assert_eq!(log.records[3], done);
    assert_eq!(done.phase, OpPhase::Done);
    assert_eq!(done.op_id, op.op_id);
    assert_eq!(refs(&f), format!("refs/wuji/a {0}\nrefs/wuji/b {0}\n", f.objects[1]));
    assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
}

#[test]
#[ignore = "subprocess entry point; parent releases the step through stdin"]
fn held_apply_worker() {
    let path = std::path::PathBuf::from(std::env::var_os("WUJI_TEST_REPO").unwrap());
    let objects = ["WUJI_TEST_OLD", "WUJI_TEST_NEW", "WUJI_TEST_FOREIGN"]
        .map(|key| Oid::parse(&std::env::var(key).unwrap()).unwrap());
    let git = Git::new(&path);
    let result = apply_protected_with_step(&git, &path.join(".git"), &operation(&objects), &[], &[], || {
        println!("WUJI_HELD_APPLY_STEP");
        std::io::stdout().flush().unwrap();
        std::io::stdin().read_to_end(&mut Vec::new()).unwrap();
        Ok(())
    }).unwrap();
    assert!(matches!(result.outcome, ApplyOutcome::Done(_)));
}
