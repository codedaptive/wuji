// codechi:test zut

use super::find_done_record;
use crate::store::{OpPhase, OpRecord, OpResult};

fn rec(op_id: &str, key: &str, phase: OpPhase) -> OpRecord {
    let result = match phase {
        OpPhase::Intent => None,
        OpPhase::Done => Some(OpResult::Moved),
        OpPhase::Failed => Some(OpResult::NotMoved { refs: Vec::new() }),
    };
    OpRecord {
        op_id: op_id.to_string(),
        key: key.to_string(),
        kind: "land".to_string(),
        actor: "agent-a".to_string(),
        reason: "squash lands".to_string(),
        at: 1,
        phase,
        moves: Vec::new(),
        result,
    }
}

#[test]
fn finds_the_done_record_with_the_key() {
    let rows = [
        rec("1", "k", OpPhase::Intent),
        rec("1", "k", OpPhase::Failed),
        rec("2", "k-longer", OpPhase::Done),
        rec("3", "k", OpPhase::Done),
        rec("4", "k", OpPhase::Done),
    ];
    for (len, expected) in [(0, None), (3, None), (4, Some("3")), (5, Some("3"))] {
        assert_eq!(find_done_record(&rows[..len], "k").map(|r| r.op_id.as_str()), expected, "{len}");
    }
}
