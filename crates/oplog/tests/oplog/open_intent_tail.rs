// codechi:test zit
use crate::support::{operation, Fixture};
use oplog::{close_record, encode_marked_record, intent_record, open_intent, open_intents, oplog_path,
    read_op_log, OpPhase, OpResult, OplogError, RefMove};
use std::fs;

#[test]
fn open_intent_tail_matches_whole_log() {
    let f = Fixture::new();
    let mut op = operation(&f.objects);
    let mut bytes = Vec::new();
    for i in 0..3000 {
        op.op_id = match i {
            0 => "early-open".into(), 1 => "early-closed".into(),
            2997 => "late-open".into(), 2998 => "late-closed".into(),
            _ => format!("filler-{i}"),
        };
        let intent = intent_record(&op);
        bytes.extend_from_slice(encode_marked_record(&intent, &[], None).as_bytes());
        bytes.push(b'\n');
        if i == 1 || i == 2998 {
            let (phase, result) = if i == 1 {
                (OpPhase::Done, OpResult::Moved)
            } else {
                (OpPhase::Failed, OpResult::NotMoved { refs: vec![] })
            };
            bytes.extend_from_slice(encode_marked_record(&close_record(&intent, phase, result, 101), &[], None).as_bytes());
            bytes.push(b'\n');
        }
        if i == 1500 { bytes.extend_from_slice(b"{\"op_id\":\"torn\n"); }
    }
    bytes.extend_from_slice(b"{\"op_id\":\"torn-tail");
    let path = oplog_path(&f.common);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
    let log = read_op_log(&f.common).unwrap();
    let open = open_intents(&log.records);
    for id in ["early-open", "early-closed", "late-open", "late-closed", "filler-1501", "absent"] {
        let expected = open.iter().rev().find(|r| r.op_id == id).map(|r| r.moves.clone());
        assert_eq!(open_intent(&f.common, id).unwrap(), expected, "{id}");
    }
}

#[test]
fn open_intent_tail_stops_before_early_malformed_line() {
    let f = Fixture::new();
    let mut op = operation(&f.objects);
    let mut bytes = b"not json\n".to_vec();
    for i in 0..2500 {
        op.op_id = if i == 2499 { "late-open".into() } else { format!("filler-{i}") };
        bytes.extend_from_slice(encode_marked_record(&intent_record(&op), &[], None).as_bytes());
        bytes.push(b'\n');
    }
    let path = oplog_path(&f.common);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
    let expected = vec![
        RefMove { refname: "refs/wuji/a".into(), old: Some(f.objects[0].clone()), new: f.objects[1].clone() },
        RefMove { refname: "refs/wuji/b".into(), old: Some(f.objects[0].clone()), new: f.objects[1].clone() },
    ];
    assert!(matches!(read_op_log(&f.common), Err(OplogError::Malformed { .. })));
    let actual = open_intent(&f.common, "late-open");
    assert!(matches!(&actual, Ok(Some(moves)) if *moves == expected), "{actual:?}");
}
