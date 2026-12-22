// codechi:test zut

use wuji_types::Oid;

use super::find_undo_target;
use crate::store::{OpPhase, OpRecord, RefMove};

fn rec(op_id: &str, kind: &str, phase: OpPhase, refs: &[&str]) -> OpRecord {
    OpRecord {
        op_id: op_id.to_string(),
        key: format!("key-{op_id}"),
        kind: kind.to_string(),
        actor: "agent-a".to_string(),
        reason: "test".to_string(),
        at: 1763030400,
        phase,
        moves: refs
            .iter()
            .map(|r| RefMove {
                refname: r.to_string(),
                old: None,
                new: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(),
            })
            .collect(),
        result: None,
    }
}

fn scope(refs: &[&str]) -> Vec<String> {
    refs.iter().map(|r| r.to_string()).collect()
}

#[test]
fn picks_the_last_of_several() {
    let records = [
        rec("first", "land", OpPhase::Done, &["refs/a", "refs/b"]),
        rec("redo", "undo", OpPhase::Done, &["refs/b"]),
        rec("next", "land", OpPhase::Intent, &["refs/a"]),
        rec("next", "land", OpPhase::Failed, &["refs/a"]),
        rec("last", "land", OpPhase::Done, &["refs/abc"]),
    ];
    for (names, expected) in [
        (scope(&[]), None), (scope(&["refs/ab"]), None),
        (scope(&["refs/a"]), Some(0)), (scope(&["refs/a", "refs/b"]), Some(1)),
    ] {
        assert_eq!(find_undo_target(&records, &names), expected, "{names:?}");
    }
}
