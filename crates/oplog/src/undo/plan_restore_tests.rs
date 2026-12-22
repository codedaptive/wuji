// codechi:test zut

use wuji_types::Oid;

use super::plan_restore;
use crate::store::{OpPhase, OplogError, OpRecord, RefMove};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const ZERO: &str = "0000000000000000000000000000000000000000";
const MAIN: &str = "refs/heads/main";
const OTHER: &str = "refs/heads/other";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove {
        refname: refname.to_string(),
        old: old.map(oid),
        new: oid(new),
    }
}

fn rec(op_id: &str, moves: Vec<RefMove>) -> OpRecord {
    OpRecord {
        op_id: op_id.to_string(),
        key: format!("key-{op_id}"),
        kind: "land".to_string(),
        actor: "agent-a".to_string(),
        reason: "test".to_string(),
        at: 1763030400,
        phase: OpPhase::Done,
        moves,
        result: None,
    }
}

fn now(refname: &str, value: Option<&str>) -> (String, Option<Oid>) {
    (refname.to_string(), value.map(oid))
}

#[test]
fn unknown_op_even_with_nothing_current() {
    let records = vec![rec("op-1", vec![mv(MAIN, Some(A), B)])];
    match plan_restore(&records, "op-9", &[]) {
        Err(OplogError::UnknownOp { op_id }) => assert_eq!(op_id, "op-9"),
        other => panic!("expected UnknownOp, got {other:?}"),
    }
}

#[test]
fn value_unknown_for_one_ref() {
    let records = vec![rec("op-1", vec![mv(MAIN, Some(A), B)])];
    match plan_restore(&records, "op-1", &[now(MAIN, Some(C)), now(OTHER, Some(A))]) {
        Err(OplogError::ValueUnknown { op_id, refname }) => {
            assert_eq!(op_id, "op-1");
            assert_eq!(refname, OTHER);
        }
        other => panic!("expected ValueUnknown, got {other:?}"),
    }
}

#[test]
fn restores_to_what_the_ops_closing_record_left() {
    let records = [
        OpRecord { phase: OpPhase::Intent, ..rec("pivot", vec![mv(MAIN, Some(A), B)]) },
        rec("pivot", vec![mv(MAIN, Some(A), B)]),
        OpRecord { phase: OpPhase::Failed, ..rec("failed", vec![mv(MAIN, Some(B), C)]) },
        rec("later", vec![mv(OTHER, None, C)]),
        rec("last", vec![mv(OTHER, Some(C), B)]),
    ];
    for (id, current, expected) in [
        ("pivot", vec![now(MAIN, Some(C)), now(MAIN, Some(A))], vec![mv(MAIN, Some(C), B)]),
        ("failed", vec![now(MAIN, None)], vec![mv(MAIN, None, B)]),
        ("pivot", vec![now(OTHER, Some(B))], vec![mv(OTHER, Some(B), ZERO)]),
        ("pivot", vec![now(OTHER, None), now(MAIN, Some(B))], vec![]),
    ] {
        assert_eq!(plan_restore(&records, id, &current).unwrap(), expected, "{id} {current:?}");
    }
}
