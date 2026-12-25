// codechi:test zut
use crate::{recover_fold, OpPhase, OpRecord, OpResult, OplogError};

fn record(op_id: &str) -> OpRecord {
    OpRecord {
        op_id: op_id.into(),
        key: "land:zone-a".into(),
        kind: "land".into(),
        actor: "agent-a".into(),
        reason: "squash lands".into(),
        at: 7,
        phase: OpPhase::Done,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    }
}

fn unknown(op_id: &str) -> OplogError {
    OplogError::UnknownOp { op_id: op_id.into() }
}

#[test]
fn all_ok_answers_every_record() {
    let closed = recover_fold(vec![Ok(record("op-a")), Ok(record("op-b"))], Ok(())).unwrap();
    assert_eq!(closed, vec![record("op-a"), record("op-b")]);
}

#[test]
fn empty_with_held_ok_answers_empty() {
    assert_eq!(recover_fold(vec![], Ok(())).unwrap(), vec![]);
}

#[test]
fn empty_with_held_err_answers_the_held_error() {
    let stopped = recover_fold(vec![], Err(unknown("held"))).unwrap_err();
    assert_eq!(stopped.closed, vec![]);
    assert!(matches!(stopped.error, OplogError::UnknownOp { op_id } if op_id == "held"));
}

#[test]
fn first_err_wins_and_every_ok_is_kept_in_order() {
    let settled = vec![
        Ok(record("op-a")),
        Err(unknown("e1")),
        Ok(record("op-b")),
        Err(unknown("e2")),
        Ok(record("op-c")),
    ];
    let stopped = recover_fold(settled, Ok(())).unwrap_err();
    assert_eq!(stopped.closed, vec![record("op-a"), record("op-b"), record("op-c")]);
    assert!(matches!(stopped.error, OplogError::UnknownOp { op_id } if op_id == "e1"));
}

#[test]
fn settled_err_wins_over_the_held_err() {
    let settled = vec![Ok(record("op-a")), Err(unknown("e1"))];
    let stopped = recover_fold(settled, Err(unknown("e2"))).unwrap_err();
    assert_eq!(stopped.closed, vec![record("op-a")]);
    assert!(matches!(stopped.error, OplogError::UnknownOp { op_id } if op_id == "e1"));
}
