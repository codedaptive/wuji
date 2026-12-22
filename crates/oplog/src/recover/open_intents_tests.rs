// codechi:test zut
use crate::{open_intents, OpPhase, OpRecord};

#[test]
fn open_intents_are_kept_in_log_order() {
    use OpPhase::*;
    let record = |id: &str, phase| OpRecord {
        op_id: id.into(), key: id.into(), kind: "join".into(), actor: "agent".into(),
        reason: "save".into(), at: 1, phase, moves: vec![], result: None,
    };
    let log = [
        record("z", Done), record("z", Intent), record("b", Intent), record("c", Intent),
        record("a", Intent), record("b", Done), record("c", Failed),
    ];
    assert!(open_intents(&[]).is_empty());
    assert_eq!(open_intents(&log), [&log[1], &log[4]]);
}
