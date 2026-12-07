//! The protected step is logged before it runs, and its result controls the ref transaction.

use crate::support::{commit, operation, set_ref, test_op, Fixture};
use oplog::{
    apply_protected_with_step, intent_record, oplog_path, read_op_log, recover, ApplyOutcome,
    OpPhase, OpResult, OplogError, ProtectedRef, RefMove,
};
use std::{fs, panic::{catch_unwind, AssertUnwindSafe}};

#[test]
fn protected_step_runs_between_intent_and_transaction() {
    let f = Fixture::new();
    let op = operation(&f.objects);
    let done = apply_protected_with_step(&f.git, &f.common, &op, &[], || {
        let log = read_op_log(&f.common).unwrap();
        assert_eq!(log.records, vec![intent_record(&op)]);
        assert_eq!(log.records[0].phase, OpPhase::Intent);
        assert_eq!(log.records[0].result, None);
        assert_eq!(f.git.read_ref("refs/wuji/a").unwrap(), Some(f.objects[0].clone()));
        Ok(())
    }).unwrap();
    let ApplyOutcome::Done(done) = done else { panic!("expected Done: {done:?}") };
    assert_eq!(f.git.read_ref("refs/wuji/a").unwrap(), Some(f.objects[1].clone()));
    let log = read_op_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0], intent_record(&op));
    assert_eq!(log.records[1], done);
    assert_eq!(done.phase, OpPhase::Done);
    assert_eq!(done.result, Some(OpResult::Moved));
}

#[test]
fn protected_step_failure_closes_intent_and_returns_the_error() {
    let f = Fixture::new();
    let op = operation(&f.objects);
    let error = apply_protected_with_step(&f.git, &f.common, &op, &[], || {
        Err(OplogError::EvidenceRecord { refname: "teardown".into() })
    }).unwrap_err();
    assert!(matches!(&error, OplogError::EvidenceRecord { refname } if refname == "teardown"));
    assert_eq!(error.to_string(), "teardown is an evidence record, which is never moved");
    let log = read_op_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0], intent_record(&op));
    assert_eq!(log.records[1].phase, OpPhase::Failed);
    assert_eq!(log.records[1].op_id, op.op_id);
    assert_eq!(log.records[1].result, Some(OpResult::StepRefused {
        why: "teardown is an evidence record, which is never moved".into(),
    }));
    for name in ["refs/wuji/a", "refs/wuji/b"] {
        assert_eq!(f.git.read_ref(name).unwrap(), Some(f.objects[0].clone()));
    }
}

#[test]
fn protected_step_done_repeat_skips_step_and_writes_nothing() {
    let f = Fixture::new();
    let mut op = operation(&f.objects);
    let first = apply_protected_with_step(&f.git, &f.common, &op, &[], || Ok(())).unwrap();
    let ApplyOutcome::Done(done) = first else { panic!("expected Done: {first:?}") };
    let bytes = fs::read(oplog_path(&f.common)).unwrap();
    op.moves[0].refname = "heads/invalid".into();
    let repeated = apply_protected_with_step(&f.git, &f.common, &op, &[], || {
        panic!("step ran for a done key")
    }).unwrap();
    assert_eq!(repeated, ApplyOutcome::Repeated(done));
    assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), bytes);
    assert_eq!(f.git.read_ref("refs/wuji/a").unwrap(), Some(f.objects[1].clone()));
}

#[test]
fn protected_step_refusals_precede_intent_and_step() {
    for case in ["bad_name", "rewind"] {
        let f = Fixture::new();
        let root = commit(&f.git, "root", &[]);
        let child = commit(&f.git, "child", &[&root]);
        let name = "refs/heads/protected";
        set_ref(&f.git, name, &child);
        let policy = [ProtectedRef { refname: name.into(), by: "release-policy".into() }];
        let op = test_op(case, "publisher", vec![
            RefMove { refname: if case == "bad_name" { "heads/invalid" } else { "refs/wuji/a" }.into(),
                old: Some(f.objects[0].clone()), new: f.objects[1].clone() },
            RefMove { refname: name.into(), old: Some(child.clone()), new: root },
        ]);
        let error = apply_protected_with_step(&f.git, &f.common, &op, &policy, || {
            panic!("{case}: refused step ran")
        }).unwrap_err();
        match (case, error) {
            ("bad_name", OplogError::BadMove { refname, .. }) => assert_eq!(refname, "heads/invalid"),
            ("rewind", OplogError::Protected { refname, .. }) => assert_eq!(refname, name),
            (_, error) => panic!("{case}: unexpected error {error:?}"),
        }
        assert!(!oplog_path(&f.common).exists(), "{case}");
        assert_eq!(f.git.read_ref(name).unwrap(), Some(child), "{case}");
        assert_eq!(f.git.read_ref("refs/wuji/a").unwrap(), Some(f.objects[0].clone()), "{case}");
    }
}

#[test]
fn protected_step_panic_recovers_as_not_moved_and_repeat_runs_step() {
    let f = Fixture::new();
    let op = operation(&f.objects);
    let panic = catch_unwind(AssertUnwindSafe(|| {
        let _ = apply_protected_with_step(&f.git, &f.common, &op, &[], || {
            panic!("interrupted step")
        });
    }));
    assert!(panic.is_err());
    assert_eq!(read_op_log(&f.common).unwrap().records, vec![intent_record(&op)]);
    let closed = recover(&f.git, &f.common).unwrap();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].phase, OpPhase::Failed);
    assert_eq!(closed[0].result, Some(OpResult::NotMoved { refs: vec![
        ("refs/wuji/a".into(), Some(f.objects[0].clone())),
        ("refs/wuji/b".into(), Some(f.objects[0].clone())),
    ] }));
    assert_eq!(read_op_log(&f.common).unwrap().records, vec![intent_record(&op), closed[0].clone()]);
    let mut ran = false;
    let result = apply_protected_with_step(&f.git, &f.common, &op, &[], || {
        ran = true;
        Ok(())
    }).unwrap();
    assert!(ran);
    assert!(matches!(result, ApplyOutcome::Done(_)));
    for name in ["refs/wuji/a", "refs/wuji/b"] {
        assert_eq!(f.git.read_ref(name).unwrap(), Some(f.objects[1].clone()));
    }
}
