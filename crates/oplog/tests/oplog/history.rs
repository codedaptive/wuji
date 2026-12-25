// codechi:test zut
use wuji_types::HistoryFilter::{Actor, Key, Ref};
use wuji_types::OplogError;
use oplog_memory::Memory;
use std::path::Path;

#[test]
fn history_in() {
    let memory = Memory::new(Path::new("repo"));
    assert!(oplog::history_in(memory.store(), &Key("k".into())).unwrap().is_empty());
    memory.set_log_bytes(br#"{"op_id":"b","key":"k","kind":"save","actor":"me","reason":"r","at":1,"phase":"intent","moves":[{"ref":"refs/heads/z","old":null,"new":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]}
{"op_id":"a","key":"q","kind":"save","actor":"me","reason":"r","at":2,"phase":"intent","moves":[]}
{"op_id":"c","key":"k","kind":"save","actor":"you","reason":"r","at":3,"phase":"intent","moves":[]}
{"op_id":"torn"#);
    for (filter, ids) in [
        (Key("k".into()), vec!["b", "c"]), (Actor("me".into()), vec!["b", "a"]),
        (Ref("refs/heads/z".into()), vec!["b"]), (Key("missing".into()), vec![]),
    ] {
        let records = oplog::history_in(memory.store(), &filter).unwrap();
        assert_eq!(records.iter().map(|r| r.op_id.as_str()).collect::<Vec<_>>(), ids, "{filter:?}");
    }
    memory.set_log_bytes(b"{}\n");
    assert!(matches!(oplog::history_in(memory.store(), &Key("missing".into())), Err(OplogError::Malformed { .. })));
}
