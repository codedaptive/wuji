// codechi:test zut
use crate::Memory;
use std::path::Path;

#[test]
fn path() {
    let memory = Memory::new(Path::new("repo/common"));
    assert_eq!(memory.store().log.path(), Path::new("repo/common/wuji/oplog.jsonl"));
}
