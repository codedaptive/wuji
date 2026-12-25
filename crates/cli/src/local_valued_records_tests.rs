// codechi:test zut
use wuji_types::{MarkedRecord, OpPhase, OpRecord, ValuedRecord};

use crate::local_valued_records;

fn op(op_id: &str, phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: op_id.to_string(),
        key: format!("save:{op_id}"),
        kind: "save".to_string(),
        actor: "agent-a".to_string(),
        reason: "test".to_string(),
        at: 1_700_000_000,
        phase,
        moves: Vec::new(),
        result: None,
    }
}

fn values(value: &str) -> Vec<(String, String)> {
    vec![("folder_tree".to_string(), value.to_string())]
}

fn marked(op_id: &str, phase: OpPhase, value: &str, remote: Option<&str>) -> MarkedRecord {
    MarkedRecord { record: op(op_id, phase), values: values(value), remote: remote.map(str::to_string) }
}

fn valued(op_id: &str, phase: OpPhase, value: &str) -> ValuedRecord {
    ValuedRecord { record: op(op_id, phase), values: values(value) }
}

#[test]
fn keeps_only_local_records_in_log_order() {
    let rows = [
        ("an empty log", vec![], vec![]),
        (
            "local records only",
            vec![
                marked("op-b", OpPhase::Intent, "tree-1", None),
                marked("op-b", OpPhase::Done, "tree-2", None),
                marked("op-a", OpPhase::Failed, "tree-3", None),
            ],
            vec![
                valued("op-b", OpPhase::Intent, "tree-1"),
                valued("op-b", OpPhase::Done, "tree-2"),
                valued("op-a", OpPhase::Failed, "tree-3"),
            ],
        ),
        (
            "remote-marked records between local ones",
            vec![
                marked("op-push", OpPhase::Intent, "tree-1", Some("origin")),
                marked("op-b", OpPhase::Intent, "tree-2", None),
                marked("op-push", OpPhase::Done, "tree-3", Some("origin")),
                marked("op-a", OpPhase::Done, "tree-4", None),
            ],
            vec![valued("op-b", OpPhase::Intent, "tree-2"), valued("op-a", OpPhase::Done, "tree-4")],
        ),
    ];
    for (row, records, expected) in rows {
        assert_eq!(local_valued_records(&records), expected, "{row}");
    }
}
