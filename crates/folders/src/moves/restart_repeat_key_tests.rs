// codechi:test zut

use wuji_types::{OpPhase, OpRecord, RefMove};

use super::restart_repeat_key::restart_repeat_key;
use crate::test_ref_pairs::oid;

#[test]
fn restart_repeat_key_uses_the_last_completed_zone_move() {
    let start = oid(&"b".repeat(40));
    let record = OpRecord {
        op_id: "one".into(), key: "again".into(), kind: "folder-restart".into(),
        actor: "operator".into(), reason: String::new(), at: 1, phase: OpPhase::Done, result: None,
        moves: vec![RefMove { refname: "zone".into(), old: None, new: start.clone() }],
    };
    let mut wrong_tip = record.clone();
    wrong_tip.moves[0].new = oid(&"a".repeat(40));
    let other = OpRecord { kind: "folder-move".into(), ..record.clone() };
    let intent = OpRecord { phase: OpPhase::Intent, ..record.clone() };
    for (records, expected) in [
        (vec![record.clone()], Some("again")),
        (vec![record.clone(), other], None),
        (vec![wrong_tip], None),
        (vec![intent.clone()], None),
        (vec![record, intent], Some("again")),
    ] {
        assert_eq!(restart_repeat_key(&records, "zone", &start).as_deref(), expected, "{records:?}");
    }
}
