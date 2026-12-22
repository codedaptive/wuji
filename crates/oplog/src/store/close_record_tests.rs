// codechi:test zut

use wuji_types::Oid;

use super::{close_record, OpPhase, OpRecord, OpResult, RefMove};

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn intent() -> OpRecord {
    OpRecord {
        op_id: "op-1".to_string(),
        key: "land:zone-a".to_string(),
        kind: "land".to_string(),
        actor: "agent-a".to_string(),
        reason: "squash lands".to_string(),
        at: 1763030400,
        phase: OpPhase::Intent,
        moves: vec![RefMove {
            refname: "refs/heads/landing".to_string(),
            old: Some(oid("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")),
            new: oid("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        }],
        result: None,
    }
}

#[test]
fn done_keeps_identity_and_moves() {
    let stale = OpResult::Stale {
        refname: "refs/heads/landing".into(),
        actual: Some(oid("cccccccccccccccccccccccccccccccccccccccc")),
    };
    for (phase, result) in [(OpPhase::Done, OpResult::Moved), (OpPhase::Failed, stale)] {
        let expected = OpRecord { phase, result: Some(result.clone()), at: 7, ..intent() };
        assert_eq!(close_record(&intent(), phase, result, 7), expected);
    }
}
