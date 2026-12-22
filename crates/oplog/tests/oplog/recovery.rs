// codechi:test rit
use crate::support::Fixture;
use oplog::{oplog_path, read_op_log, recover};
#[cfg(unix)] // SIGKILL
use crate::support::{kill_apply, operation, refs, set_ref};
#[cfg(unix)] // SIGKILL
use oplog::{OpPhase, OpResult, OplogError};
#[cfg(unix)] // SIGKILL
use std::fs;
#[cfg(unix)] // SIGKILL
use testkit::KillPoint;

#[cfg(unix)] // SIGKILL: apply is killed after its transaction
#[test]
fn true_mixed_recovery_refuses_keeping_the_intent_open_and_logs_only_the_oplog_takeover() {
    // Joins killed apply -> foreign ref write -> recover's mixed refusal, preserving the intent.
    let f = Fixture::new();
    kill_apply(&f, KillPoint::After);
    set_ref(&f.git, "refs/wuji/b", &f.objects[2]);
    let bytes = fs::read(oplog_path(&f.common)).unwrap();
    let before = read_op_log(&f.common).unwrap().records;
    assert_eq!(before.len(), 1);
    match recover(&f.git, &f.common).unwrap_err() {
        OplogError::Mixed { op_id, key, refs } => {
            assert_eq!(op_id, "integration-op-1");
            assert_eq!(key, "integration-repeat-key");
            assert_eq!(refs, vec![
                (operation(&f.objects).moves[0].clone(), Some(f.objects[1].clone())),
                (operation(&f.objects).moves[1].clone(), Some(f.objects[2].clone())),
            ]);
        }
        other => panic!("expected Mixed: {other:?}"),
    }
    assert!(fs::read(oplog_path(&f.common)).unwrap().starts_with(&bytes));
    let records = read_op_log(&f.common).unwrap().records;
    assert_eq!(records.len(), 3);
    assert_eq!(records[0], before[0]);
    for (record, phase) in records[1..].iter().zip([OpPhase::Intent, OpPhase::Done]) {
        assert_eq!(record.phase, phase);
        assert_eq!(record.kind, "lock-takeover");
        assert!(record.moves.is_empty());
        assert!(record.reason.contains("integration-repeat-key"));
    }
    assert_eq!(records[1].op_id, records[2].op_id);
    assert_eq!(records[2].result, Some(OpResult::Moved));
    assert_eq!(refs(&f), format!("refs/wuji/a {}\nrefs/wuji/b {}\n", f.objects[1], f.objects[2]));
}

#[test]
fn recovery_of_missing_log_is_empty_writes_no_log_and_makes_the_locks_folder() {
    // Joins recover -> read_op_log on a real git common directory without a log.
    let f = Fixture::new();
    assert!(recover(&f.git, &f.common).unwrap().is_empty());
    assert!(f.common.join("wuji").join("locks").is_dir());
    assert!(!oplog_path(&f.common).exists());
    assert!(read_op_log(&f.common).unwrap().records.is_empty());
}
