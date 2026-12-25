// codechi:test zut
use crate::{OpPhase, OpRecord, OpResult, OplogError, RecoverStopped};

#[test]
fn recover_stopped_display_shows_the_error() {
    let stopped = RecoverStopped {
        closed: vec![OpRecord {
            op_id: "op-1".into(),
            key: "land:zone-a".into(),
            kind: "land".into(),
            actor: "agent-a".into(),
            reason: "squash lands".into(),
            at: 7,
            phase: OpPhase::Done,
            moves: Vec::new(),
            result: Some(OpResult::Moved),
        }],
        error: OplogError::UnknownOp {
            op_id: "op-7".into(),
        },
    };
    assert_eq!(
        stopped.to_string(),
        "cannot restore: op op-7 is not in the op log; find the op id with ccwuji log"
    );
}
