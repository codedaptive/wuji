// codechi:test zut
use wuji_types::{Oid, OpPhase, OpRecord, RefMove, ValuedRecord};

use super::find_checkout_move;
use crate::join::MoveCause;

const BRANCH: &str = "refs/heads/work-a";

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn op(kind: &str, phase: OpPhase, refname: &str, old: char, new: char) -> ValuedRecord {
    ValuedRecord {
        record: OpRecord {
            op_id: format!("op-{new}"),
            key: format!("key-{new}"),
            kind: kind.to_string(),
            actor: "work-c".to_string(),
            reason: String::new(),
            at: 1_700_000_000,
            phase,
            moves: vec![RefMove { refname: refname.to_string(), old: Some(oid(old)), new: oid(new) }],
            result: None,
        },
        values: Vec::new(),
    }
}

#[test]
fn a_checkout_is_left_behind_only_by_a_join_that_moved_its_branch_last() {
    let forward = |phase| op("join-fast-forward", phase, BRANCH, '1', '2');
    let rows = [
        ("no op", vec![], '2', None),
        ("a child's join", vec![forward(OpPhase::Done)], '2', Some(('1', MoveCause::FastForward))),
        (
            "its own rebase",
            vec![op("join-rebase", OpPhase::Done, BRANCH, '1', '2')],
            '2',
            Some(('1', MoveCause::Rebase)),
        ),
        ("a save after the join", vec![forward(OpPhase::Done), op("save", OpPhase::Done, BRANCH, '2', '3')], '3', None),
        ("a failed join", vec![forward(OpPhase::Failed)], '1', None),
        ("a join of another branch", vec![op("join-fast-forward", OpPhase::Done, "refs/heads/main", '1', '2')], '2', None),
        ("a branch moved on since", vec![forward(OpPhase::Done)], '4', None),
        (
            "another branch moved after the join",
            vec![forward(OpPhase::Done), op("save", OpPhase::Done, "refs/heads/main", '5', '6')],
            '2',
            Some(('1', MoveCause::FastForward)),
        ),
    ];
    for (name, records, tip, expected) in rows {
        let found = find_checkout_move(&records, BRANCH, &oid(tip));
        assert_eq!(
            found.map(|left| (left.old, left.new, left.cause)),
            expected.map(|(old, cause)| (oid(old), oid(tip), cause)),
            "{name}"
        );
    }
}
