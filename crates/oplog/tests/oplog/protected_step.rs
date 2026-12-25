// codechi:test zut
use crate::{apply::{movement, write_error, NAME}, protection::{policy, refused_moves}, support::StandIns, values::pairs};
use oplog::{apply_protected_with_step_in, read_valued_log_in};
use wuji_types::{ApplyOutcome, OpPhase, OpResult, OplogError};
use oplog_memory::Failure;
use wuji_api::GitRefs;

#[test]
fn protected_step_runs_between_intent_and_transaction() {
    let f = StandIns::new();
    let store = f.memory.store();
    let root = f.commit(&[], "root");
    let op = movement(NAME, None, &root);
    let mut ran = false;
    let got = apply_protected_with_step_in(&f.git, store, &op, &policy(), &pairs(), || {
        ran = true;
        assert!(f.memory.lock_files().contains_key("oplog.lock"));
        let rows = read_valued_log_in(store)?.records;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].record.phase, OpPhase::Intent);
        assert_eq!(rows[0].values, pairs());
        assert_eq!(f.git.read_ref(NAME).unwrap(), None);
        Ok(())
    }).unwrap();
    assert!(ran);
    let ApplyOutcome::Done(done) = got.outcome else { panic!() };
    assert_eq!(done.result, Some(OpResult::Moved));
    assert_eq!(got.values, pairs());
    assert_eq!(read_valued_log_in(store).unwrap().records[1].values, pairs());
    assert_eq!(f.git.read_ref(NAME).unwrap(), Some(root));
    assert!(f.memory.lock_files().is_empty());
    let before = f.memory.log_bytes();
    let again = apply_protected_with_step_in(&f.git, store, &op, &policy(), &[], || panic!()).unwrap();
    assert_eq!(again.outcome, ApplyOutcome::Repeated(done));
    assert_eq!(again.values, pairs());
    assert_eq!(f.memory.log_bytes(), before);
}

#[test]
fn protected_step_failure_closes_intent_and_returns_the_error() {
    for fail_close in [false, true] {
        let f = StandIns::new();
        let store = f.memory.store();
        let op = movement(NAME, None, &f.commit(&[], "root"));
        let result = apply_protected_with_step_in(&f.git, store, &op, &policy(), &pairs(), || {
            if fail_close { f.memory.fail_once(Failure::Append(write_error())); }
            Err(OplogError::StepRefused { why: "busy".into() })
        });
        assert!(matches!(result, Err(OplogError::StepRefused { why }) if why == "busy"));
        assert_eq!(f.git.read_ref(NAME).unwrap(), None);
        assert!(f.git.labels().is_empty());
        let rows = read_valued_log_in(store).unwrap().records;
        assert_eq!(rows[0].record.phase, OpPhase::Intent);
        assert_eq!(rows[0].values, pairs());
        if fail_close {
            assert_eq!(rows.len(), 1);
            continue;
        }
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].record.phase, OpPhase::Failed);
        assert_eq!(rows[1].record.result, Some(OpResult::StepRefused { why: "busy".into() }));
        assert_eq!(rows[1].values, pairs());
    }
}

#[test]
fn protected_step_refusals_precede_intent_and_step() {
    let f = StandIns::new();
    let mut cases = refused_moves(&f);
    cases.push(movement("refs/a..b", None, &f.commit(&[], "bad")));
    for op in cases {
        let result = apply_protected_with_step_in(&f.git, f.memory.store(), &op, &policy(), &pairs(), || panic!());
        match result.unwrap_err() {
            OplogError::Protected { refname, .. } => assert_eq!(refname, NAME),
            OplogError::BadMove { refname, .. } => assert_eq!(refname, "refs/a..b"),
            other => panic!("{other:?}"),
        }
        assert_eq!(f.memory.log_bytes(), None);
        assert!(f.git.labels().is_empty());
    }
}
