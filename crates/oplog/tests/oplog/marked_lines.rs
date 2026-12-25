// codechi:test zut
use crate::{apply::write_error, support::StandIns};
use oplog::{read_marked_log_in, read_op_log_in, read_valued_log_in};
use wuji_types::{MarkedLog, OplogError};
use oplog_memory::Failure;

const OLD: &str = r#"{"op_id":"a","key":"k","kind":"join","actor":"me","reason":"r","at":1,"phase":"intent","moves":[]}"#;
const MARKED: &str = r#"{"op_id":"b","key":"k","kind":"push","actor":"you","reason":"r","at":2,"phase":"intent","moves":[],"values":[{"name":"z","value":"1"},{"name":"a","value":"2"}],"remote":"origin"}"#;

fn mixed() -> StandIns {
    let f = StandIns::new();
    f.memory.set_log_bytes(&[OLD.as_bytes(), b"\n\n{\n\xe2\x82\n", MARKED.as_bytes()].concat());
    f
}

#[test]
fn read_marks() {
    let f = StandIns::new();
    assert_eq!(read_marked_log_in(f.memory.store()).unwrap(), MarkedLog::default());
    f.memory.set_log_bytes(b"");
    assert_eq!(read_marked_log_in(f.memory.store()).unwrap(), MarkedLog::default());
    let log = read_marked_log_in(mixed().memory.store()).unwrap();
    assert_eq!(log.torn_lines, [3, 4]);
    assert_eq!(log.records.len(), 2);
    assert_eq!(log.records[0].remote, None);
    assert_eq!(log.records[1].remote.as_deref(), Some("origin"));
    assert_eq!(log.records[1].values, [("z".into(), "1".into()), ("a".into(), "2".into())]);
    for end in 1..MARKED.len() {
        f.memory.set_log_bytes(&MARKED.as_bytes()[..end]);
        assert_eq!(read_marked_log_in(f.memory.store()).unwrap().torn_lines, [1], "{end}");
    }
}

#[test]
fn plain() {
    let f = mixed();
    f.memory.set_lock_text("oplog.lock", "not a lock record");
    let log = read_op_log_in(f.memory.store()).unwrap();
    assert_eq!(log.torn_lines, [3, 4]);
    assert_eq!(log.records.iter().map(|r| r.op_id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
}

#[test]
fn valued() {
    let log = read_valued_log_in(mixed().memory.store()).unwrap();
    assert_eq!(log.torn_lines, [3, 4]);
    assert_eq!(log.records.len(), 2);
    assert!(log.records[0].values.is_empty());
    assert_eq!(log.records[1].values, [("z".into(), "1".into()), ("a".into(), "2".into())]);
}

#[test]
fn bad_lines() {
    let f = StandIns::new();
    let store = f.memory.store();
    let base = OLD.strip_suffix('}').unwrap();
    for bad in [
        b"{}".to_vec(), b"{!]".to_vec(), b"\xffx".to_vec(), format!("{OLD} x").into_bytes(),
        format!(r#"{base},"remote":4}}"#).into_bytes(),
        format!(r#"{base},"remote":"a","remote":"b"}}"#).into_bytes(),
        format!(r#"{base},"values":[{{"name":"x","value":true}}]}}"#).into_bytes(),
        format!(r#"{base},"result":{{"outcome":"unknown"}}}}"#).into_bytes(),
        format!(r#"{base},"other":true}}"#).into_bytes(),
    ] {
        f.memory.set_log_bytes(&[OLD.as_bytes(), b"\n", &bad].concat());
        for err in [read_marked_log_in(store).unwrap_err(), read_op_log_in(store).unwrap_err(),
                    read_valued_log_in(store).unwrap_err()] {
            assert!(matches!(err, OplogError::Malformed { line: Some(2), .. }), "{bad:?}");
        }
    }
}

#[test]
fn read_error() {
    let f = StandIns::new();
    f.memory.fail_once(Failure::LogRead(write_error()));
    assert!(matches!(read_marked_log_in(f.memory.store()), Err(OplogError::Io { path, .. }) if path.ends_with("oplog.jsonl")));
}
