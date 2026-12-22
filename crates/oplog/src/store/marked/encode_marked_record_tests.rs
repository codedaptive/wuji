// codechi:test zut

use wuji_types::Oid;

use super::{decode_marked_log, encode_marked_record, MarkedLog, MarkedRecord};
use crate::store::{OpPhase, OpRecord, OpResult, RefMove};

fn record(op_id: &str, key: &str, kind: &str, actor: &str, at: u64, phase: OpPhase, result: Option<OpResult>) -> OpRecord {
    OpRecord {
        op_id: op_id.to_string(),
        key: key.to_string(),
        kind: kind.to_string(),
        actor: actor.to_string(),
        reason: "r".to_string(),
        at,
        phase,
        moves: Vec::new(),
        result,
    }
}

fn push(phase: OpPhase, result: Option<OpResult>) -> OpRecord {
    record("o", "k", "push", "a", 3, phase, result)
}

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect()
}

#[test]
fn encoded_records_read_back() {
    let moved = OpRecord {
        moves: vec![RefMove {
            refname: "refs/heads/x".to_string(),
            old: None,
            new: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
        }],
        ..push(OpPhase::Done, Some(OpResult::Moved))
    };
    let cases = vec![
        (push(OpPhase::Intent, None), Vec::new(), None),
        (push(OpPhase::Failed, Some(OpResult::StepRefused { why: "a\nb".into() })), vec![], None),
        (push(OpPhase::Failed, Some(OpResult::Stale { refname: "refs/x".into(), actual: None })), vec![], None),
        (push(OpPhase::Intent, None), Vec::new(), Some("origin")),
        (moved.clone(), pairs(&[("folder_tree", "abc")]), None),
        (moved, pairs(&[("q\"\\", "\u{1}\t主")]), Some("up\"st\\re\nam")),
        (
            push(OpPhase::Failed, Some(OpResult::NotMoved { refs: Vec::new() })),
            pairs(&[("a", "1"), ("a", "1")]),
            Some(""),
        ),
    ];
    for (r, values, remote) in cases {
        let line = encode_marked_record(&r, &values, remote);
        assert!(!line.contains('\n'));
        assert_eq!(
            decode_marked_log(line.as_bytes()).unwrap(),
            MarkedLog {
                records: vec![MarkedRecord { record: r, values, remote: remote.map(str::to_string) }],
                torn_lines: Vec::new(),
            },
            "{line}"
        );
    }
}

#[test]
fn a_mark_goes_after_the_values() {
    assert_eq!(encode_marked_record(&push(OpPhase::Intent, None), &[], None),
        r#"{"op_id":"o","key":"k","kind":"push","actor":"a","reason":"r","at":3,"phase":"intent","moves":[]}"#);
    assert_eq!(
        encode_marked_record(
            &record("o", "k", "push", "a", 7, OpPhase::Intent, None),
            &pairs(&[("n", "v")]),
            Some("origin")
        ),
        "{\"op_id\":\"o\",\"key\":\"k\",\"kind\":\"push\",\"actor\":\"a\",\"reason\":\"r\",\"at\":7,\
         \"phase\":\"intent\",\"moves\":[],\"values\":[{\"name\":\"n\",\"value\":\"v\"}],\
         \"remote\":\"origin\"}"
    );
}
