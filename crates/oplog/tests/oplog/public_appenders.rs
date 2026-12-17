// codechi:test zit
use super::locks::holder;
use crate::support::{operation, Fixture};
use oplog::{
    acquire_lock, append_op_record, append_valued_record, apply, intent_record, oplog_path,
    read_op_log, read_valued_log, recover, release_lock, ApplyOutcome, KillPidProbe, LockError,
    LockName, OpPhase, OpResult, OplogError, ValuedRecord,
};
use std::time::Duration;

fn waits_for_holder(valued: bool) {
    let f = Fixture::new();
    let record = intent_record(&operation(&f.objects));
    let values = if valued { vec![("folder_tree".into(), "tree-1".into())] } else { vec![] };
    let lock = acquire_lock(&f.common, &LockName::Oplog, &holder("append-holder"), &KillPidProbe).unwrap();
    let lock_path = lock.path.clone();
    let (finished_while_held, log_existed_while_held) = std::thread::scope(|scope| {
        let (started, running) = std::sync::mpsc::channel();
        let common = &f.common;
        let record = &record;
        let values = &values;
        let worker = scope.spawn(move || {
            started.send(()).unwrap();
            if valued {
                append_valued_record(common, record, values)
            } else {
                append_op_record(common, record)
            }
        });
        running.recv().unwrap();
        std::thread::sleep(Duration::from_millis(300));
        let observed = (worker.is_finished(), oplog_path(&f.common).exists());
        release_lock(&lock).unwrap();
        worker.join().unwrap().unwrap();
        observed
    });
    assert!(!finished_while_held, "append must wait for the live holder");
    assert!(!log_existed_while_held, "append must not write while oplog is held");
    let log = read_valued_log(&f.common).unwrap();
    assert!(log.torn_lines.is_empty());
    assert_eq!(log.records, vec![ValuedRecord { record, values }]);
    assert!(!lock_path.exists());
}

macro_rules! wait_cases {
    ($($name:ident: $valued:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            waits_for_holder($valued);
        })+
    };
}

wait_cases! {
    plain_append_waits_then_writes: false,
    valued_append_waits_then_writes: true,
}

#[test]
fn append_past_bound_refuses_naming_holder_without_writing() {
    let f = Fixture::new();
    let me = holder("bounded-holder");
    let lock = acquire_lock(&f.common, &LockName::Oplog, &me, &KillPidProbe).unwrap();
    let result = append_op_record(&f.common, &intent_record(&operation(&f.objects)));
    let log_exists = oplog_path(&f.common).exists();
    release_lock(&lock).unwrap();
    assert!(result.is_err(), "append must refuse a holder past the bound");
    match result {
        Err(OplogError::Lock(LockError::Held { holder, .. })) => assert_eq!(holder, me),
        other => panic!("expected held oplog lock: {other:?}"),
    }
    assert!(!log_exists);
}

#[test]
fn apply_and_recover_finish_with_an_open_public_intent() {
    let f = Fixture::new();
    let mut open = operation(&f.objects);
    open.op_id = "open-intent".into();
    open.key = "open-key".into();
    open.moves.clear();
    let intent = intent_record(&open);
    append_op_record(&f.common, &intent).unwrap();

    let applied = apply(&f.git, &f.common, &operation(&f.objects)).unwrap();
    assert!(matches!(applied, ApplyOutcome::Done(_)));
    let closed = recover(&f.git, &f.common).unwrap();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].op_id, "open-intent");
    assert_eq!(closed[0].key, "open-key");
    assert_eq!(closed[0].phase, OpPhase::Done);
    assert_eq!(closed[0].result, Some(OpResult::Moved));
    let log = read_op_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 4);
    assert_eq!(log.records[0], intent);
    assert_eq!(log.records[3], closed[0]);
    assert!(!f.common.join("wuji/locks/oplog.lock").exists());
}
