// codechi:test zut
use super::local_records_in;
use crate::store::encode_marked_record;
use oplog_memory::Memory;
use std::path::Path;
use wuji_types::{OpPhase, OpRecord, OpResult};

#[test]
fn local_records_in_keeps_local_records_in_log_order() {
    let memory = Memory::new(Path::new("common"));
    let rows = [
        ("local-first", OpPhase::Done, None),
        ("remote", OpPhase::Intent, Some("origin")),
        ("local-open", OpPhase::Intent, None),
        ("remote", OpPhase::Done, Some("origin")),
        ("local-last", OpPhase::Done, None),
    ];
    let mut bytes = String::new();
    let mut input = Vec::new();
    for (id, phase, remote) in rows {
        let record = OpRecord {
            op_id: id.into(), key: format!("key-{id}"), kind: "move".into(),
            actor: "agent".into(), reason: "update".into(), phase, at: 1,
            moves: vec![], result: if phase == OpPhase::Done { Some(OpResult::Moved) } else { None },
        };
        bytes.push_str(&encode_marked_record(&record, &[], remote));
        bytes.push('\n');
        input.push(record);
    }
    memory.set_log_bytes(bytes.as_bytes());
    let records = local_records_in(memory.store()).unwrap();
    assert_eq!(records.iter().map(|record| record.op_id.as_str()).collect::<Vec<_>>(),
        ["local-first", "local-open", "local-last"]);
    assert_eq!(records, [input[0].clone(), input[2].clone(), input[4].clone()]);
}
