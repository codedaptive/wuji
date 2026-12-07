//! The protected step is logged before it runs, and its result controls the ref transaction.

use crate::support::{commit, operation, set_ref, test_op, Fixture};
use oplog::{
    apply_protected_with_step, intent_record, oplog_path, read_valued_log, recover, ApplyOutcome,
    OpPhase, OpResult, OplogError, ProtectedRef, RefMove, ValuedOutcome,
};
use std::{fs, panic::{catch_unwind, AssertUnwindSafe}};

#[test]
fn protected_step_runs_between_intent_and_transaction() {
    let f = Fixture::new();
    let op = operation(&f.objects);
    let values = vec![("folder".into(), "a".into()), ("note".into(), "x".into())];
    let got = apply_protected_with_step(&f.git, &f.common, &op, &[], &values, || {
        let log = read_valued_log(&f.common).unwrap();
        assert_eq!(log.records.len(), 1);
        assert_eq!(log.records[0].record, intent_record(&op));
        assert_eq!(log.records[0].record.phase, OpPhase::Intent);
        assert_eq!(log.records[0].record.result, None);
        assert_eq!(log.records[0].values, values);
        assert_eq!(f.git.read_ref("refs/wuji/a").unwrap(), Some(f.objects[0].clone()));
        Ok(())
    }).unwrap();
    assert_eq!(got.values, values);
    let ApplyOutcome::Done(done) = got.outcome else { panic!("expected Done: {got:?}") };
    assert_eq!(f.git.read_ref("refs/wuji/a").unwrap(), Some(f.objects[1].clone()));
    let log = read_valued_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0].record, intent_record(&op));
    assert_eq!(log.records[0].values, values);
    assert_eq!(log.records[1].record, done);
    assert_eq!(log.records[1].values, values);
    assert_eq!(done.phase, OpPhase::Done);
    assert_eq!(done.result, Some(OpResult::Moved));
}

#[test]
fn protected_step_failure_closes_intent_and_returns_the_error() {
    let f = Fixture::new();
    let op = operation(&f.objects);
    let values = vec![("folder".into(), "a".into()), ("note".into(), "x".into())];
    let error = apply_protected_with_step(&f.git, &f.common, &op, &[], &values, || {
        Err(OplogError::EvidenceRecord { refname: "teardown".into() })
    }).unwrap_err();
    assert!(matches!(&error, OplogError::EvidenceRecord { refname } if refname == "teardown"));
    assert_eq!(error.to_string(), "teardown is an evidence record, which is never moved");
    let log = read_valued_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0].record, intent_record(&op));
    assert_eq!(log.records[0].values, values);
    assert_eq!(log.records[1].record.phase, OpPhase::Failed);
    assert_eq!(log.records[1].record.op_id, op.op_id);
    assert_eq!(log.records[1].record.result, Some(OpResult::StepRefused {
        why: "teardown is an evidence record, which is never moved".into(),
    }));
    assert_eq!(log.records[1].values, values);
    for name in ["refs/wuji/a", "refs/wuji/b"] {
        assert_eq!(f.git.read_ref(name).unwrap(), Some(f.objects[0].clone()));
    }
}

#[test]
fn protected_step_done_repeat_skips_step_and_writes_nothing() {
    let f = Fixture::new();
    let mut op = operation(&f.objects);
    let values = vec![("folder".into(), "a".into()), ("note".into(), "x".into())];
    let first = apply_protected_with_step(&f.git, &f.common, &op, &[], &values, || Ok(())).unwrap();
    assert_eq!(first.values, values);
    let ApplyOutcome::Done(done) = first.outcome else { panic!("expected Done: {first:?}") };
    let bytes = fs::read(oplog_path(&f.common)).unwrap();
    op.moves[0].refname = "heads/invalid".into();
    let other_values = vec![("folder".into(), "different".into())];
    let repeated = apply_protected_with_step(&f.git, &f.common, &op, &[], &other_values, || {
        panic!("step ran for a done key")
    }).unwrap();
    assert_eq!(repeated, ValuedOutcome { outcome: ApplyOutcome::Repeated(done), values });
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
        let values = vec![("folder".into(), "a".into()), ("note".into(), "x".into())];
        let error = apply_protected_with_step(&f.git, &f.common, &op, &policy, &values, || {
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
    let values = vec![("folder".into(), "a".into()), ("note".into(), "x".into())];
    let panic = catch_unwind(AssertUnwindSafe(|| {
        let _ = apply_protected_with_step(&f.git, &f.common, &op, &[], &values, || {
            panic!("interrupted step")
        });
    }));
    assert!(panic.is_err());
    let log = read_valued_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].record, intent_record(&op));
    assert_eq!(log.records[0].values, values);
    let closed = recover(&f.git, &f.common).unwrap();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].phase, OpPhase::Failed);
    assert_eq!(closed[0].result, Some(OpResult::NotMoved { refs: vec![
        ("refs/wuji/a".into(), Some(f.objects[0].clone())),
        ("refs/wuji/b".into(), Some(f.objects[0].clone())),
    ] }));
    let log = read_valued_log(&f.common).unwrap();
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0].record, intent_record(&op));
    assert_eq!(log.records[0].values, values);
    assert_eq!(log.records[1].record, closed[0]);
    assert_eq!(log.records[1].values, values);
    let mut ran = false;
    let result = apply_protected_with_step(&f.git, &f.common, &op, &[], &values, || {
        ran = true;
        Ok(())
    }).unwrap();
    assert!(ran);
    assert_eq!(result.values, values);
    assert!(matches!(result.outcome, ApplyOutcome::Done(_)));
    for name in ["refs/wuji/a", "refs/wuji/b"] {
        assert_eq!(f.git.read_ref(name).unwrap(), Some(f.objects[1].clone()));
    }
}
