// codechi:test rit
//! closed_ops: Done is "done", Failed "rolled-back", an Intent left out, in the records' order.

use wuji_types::{OpPhase, OpRecord};

use super::closed_ops;

fn record(op_id: &str, phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: op_id.to_string(),
        key: "k".to_string(),
        kind: "land".to_string(),
        actor: "a".to_string(),
        reason: String::new(),
        at: 0,
        phase,
        moves: Vec::new(),
        result: None,
    }
}

#[test]
fn closed_records_in_order() {
    let rows = [
        (Vec::new(), Vec::new()),
        (vec![record("op-1", OpPhase::Intent)], Vec::new()),
        (vec![record("op-1", OpPhase::Done)], vec![("op-1", "done")]),
        (
            vec![record("op-3", OpPhase::Failed), record("op-2", OpPhase::Intent), record("op-1", OpPhase::Done)],
            vec![("op-3", "rolled-back"), ("op-1", "done")],
        ),
    ];
    for (records, expected) in rows {
        let expected: Vec<(String, &str)> = expected.into_iter().map(|(op, closed)| (op.to_string(), closed)).collect();
        assert_eq!(closed_ops(&records), expected, "{records:?}");
    }
}
