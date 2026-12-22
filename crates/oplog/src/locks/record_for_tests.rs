// codechi:test zut
use super::LockRecord;

pub(super) fn record_for_tests(pid: u32) -> LockRecord {
    LockRecord {
        pid,
        start: Some(10),
        host: "omega".into(),
        key: format!("op-{pid}"),
        since: 1,
    }
}
