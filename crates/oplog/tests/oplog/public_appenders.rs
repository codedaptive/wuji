// codechi:test zut
use crate::{oplog_lock::HELD, apply::test_op, support::StandIns, values::pairs};
use oplog::{append_op_record_in, append_valued_record_in, intent_record, read_valued_log_in};
use wuji_types::{LockError, OplogError};

#[test]
fn plain_lines() {
    let line = r#"{"op_id":"i","key":"key:i","kind":"join","actor":"me","reason":"update","at":100,"phase":"intent","moves":[]}"#;
    for (tail, prefix) in [("", ""), ("{", "{\n"), ("{\n", "{\n")] {
        let f = StandIns::new();
        f.memory.set_log_bytes(tail.as_bytes());
        append_op_record_in(f.memory.store(), &intent_record(&test_op("i", "me", vec![]))).unwrap();
        assert_eq!(f.memory.log_bytes().unwrap(), format!("{prefix}{line}\n").as_bytes());
    }
}

#[test]
fn valued_lines() {
    for values in [vec![], pairs()] {
        let f = StandIns::new();
        let record = intent_record(&test_op("i", "me", vec![]));
        append_valued_record_in(f.memory.store(), &record, &values).unwrap();
        let bytes = f.memory.log_bytes().unwrap();
        let line = std::str::from_utf8(&bytes).unwrap();
        assert!(line.ends_with("}\n"));
        assert_eq!(line.contains(r#""values":"#), !values.is_empty());
        let log = read_valued_log_in(f.memory.store()).unwrap();
        assert_eq!(log.records.len(), 1);
        assert_eq!(log.records[0].record, record);
        assert_eq!(log.records[0].values, values);
    }
}

#[test]
fn append_past_bound_refuses_naming_holder_without_writing() {
    let f = StandIns::new();
    f.memory.set_lock_text("oplog.lock", HELD);
    let record = intent_record(&test_op("i", "me", vec![]));
    for result in [append_op_record_in(f.memory.store(), &record), append_valued_record_in(f.memory.store(), &record, &pairs())] {
        assert!(matches!(result, Err(OplogError::Lock(LockError::Held { holder, .. })) if holder.key == "other"));
        assert_eq!(f.memory.log_bytes(), None);
    }
}
