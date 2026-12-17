// codechi:test rit
//! resolution_pairs_of: an op with no values or only other values gives no pairs; two good resolution values give
//! both pairs in order; a good value then a bad one is RecordedStateCorrupt with the op's id and a reason starting
//! with the bad value's name. Ops are built as data; the expected pairs are written out by hand.

use crate::resolution_pair::ResolutionPair;
use crate::resolution_pairs_of::resolution_pairs_of;
use crate::JoinRunError;
use gitio::Oid;
use oplog::{OpPhase, OpRecord, OpResult, ValuedRecord};

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn op(values: &[(&str, String)]) -> ValuedRecord {
    ValuedRecord {
        record: OpRecord {
            op_id: "op-31".to_string(),
            key: "join-rebase:refs/heads/request/r1:op-31".to_string(),
            kind: "join-rebase".to_string(),
            actor: "42@host".to_string(),
            reason: "resolve".to_string(),
            at: 9,
            phase: OpPhase::Done,
            moves: vec![],
            result: Some(OpResult::Moved),
        },
        values: values.iter().map(|(name, value)| (name.to_string(), value.clone())).collect(),
    }
}

#[test]
fn resolution_pairs_of_decodes_every_resolution_value_in_order() {
    let ones = "1".repeat(40);
    let twos = "2".repeat(40);
    let threes = "3".repeat(40);
    let first = ResolutionPair { key: "k1".to_string(), before: None, after: oid('1') };
    let second = ResolutionPair { key: "k2".to_string(), before: Some(oid('2')), after: oid('3') };
    let rows: Vec<(&str, ValuedRecord, Vec<ResolutionPair>)> = vec![
        ("no values", op(&[]), vec![]),
        ("only other values", op(&[("join_state", "{}".to_string()), ("folder_tree", ones.clone())]), vec![]),
        (
            "two good values",
            op(&[
                ("resolution k1", format!("none {ones}")),
                ("folder_tree", ones.clone()),
                ("resolution k2", format!("{twos} {threes}")),
            ]),
            vec![first, second],
        ),
    ];
    for (row, record, expected) in rows {
        assert_eq!(resolution_pairs_of(&record).unwrap(), expected, "{row}");
    }
    let bad = op(&[("resolution k1", format!("none {ones}")), ("resolution k2", "not a pair".to_string())]);
    match resolution_pairs_of(&bad) {
        Err(JoinRunError::RecordedStateCorrupt { op_id, reason }) => {
            assert_eq!(op_id, "op-31");
            assert!(reason.starts_with("resolution k2: "), "{reason}");
        }
        other => panic!("expected RecordedStateCorrupt, got {other:?}"),
    }
}
