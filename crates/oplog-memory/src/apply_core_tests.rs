use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use crate::test_op::test_op;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{ApplyOutcome, OpPhase, OpResult, OplogError, ProtectedRef};

#[test]
fn apply_protected_with_values() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let mut op = test_op(&git);
    let parent = op.moves[0].new.clone();
    let tree = git.tree_of_files(&[]).unwrap();
    let child = git.commit_tree(&tree, std::slice::from_ref(&parent), "child\n", None, None).unwrap();
    op.moves[0].new = child.clone();
    let guard = ProtectedRef { refname: "refs/heads/topic".into(), by: "tester".into() };
    let first = log.apply_protected_with_values(&op, std::slice::from_ref(&guard),
        &[("a".into(), "original".into())]).unwrap();
    let ApplyOutcome::Done(done) = first.outcome else { panic!() };
    op.op_id = "retry".into();
    op.moves[0].old = Some(child.clone());
    op.moves[0].new = parent;
    let retry = log.apply_protected_with_values(&op, &[guard], &[]).unwrap();
    assert_eq!(retry.outcome, ApplyOutcome::Repeated(done));
    assert_eq!(retry.values, [("a".into(), "original".into())]);
    assert_eq!(git.read_ref("refs/heads/topic").unwrap(), Some(child));
    assert_eq!(log.read_op_log().unwrap().records.len(), 2);
}

#[test]
fn apply_protected_with_step() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let op = test_op(&git);
    let error = OplogError::StepRefused { why: "busy".into() };
    let why = error.to_string();
    let refused = log.apply_protected_with_step(&op, &[], &[("a".into(), "b".into())], || {
        assert_eq!(log.open_intent("op-1").unwrap(), Some(op.moves.clone()));
        Err(error)
    });
    assert!(matches!(refused, Err(OplogError::StepRefused { why }) if why == "busy"));
    let entries = log.read_valued_log().unwrap().records;
    assert_eq!(entries[1].record.phase, OpPhase::Failed);
    assert_eq!(entries[1].record.result, Some(OpResult::StepRefused { why }));
    assert_eq!(entries[1].values, [("a".into(), "b".into())]);
    assert_eq!(git.read_ref("refs/heads/topic").unwrap(), None);
}
