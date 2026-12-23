// codechi:test rit
use super::move_support::{assert_move_op, MoveFixture};
use crate::support::{run, write};
use oplog::read_op_log;
use std::fs;

#[test]
fn ignored_obstruction_is_replaced_by_the_target_blob_while_unrelated_ignored_work_survives() {
    let m = MoveFixture::new();
    fs::write(m.f.common.join("info/exclude"), b"/kit/zone/new\n/local-ignored\n").unwrap();
    write(&m.folder, "kit/zone/new", b"ignored bytes may be replaced\n");
    write(&m.folder, "local-ignored", b"unrelated ignored bytes stay\n");
    assert_eq!(run(&m.local, &["check-ignore", "--", "kit/zone/new"]), b"kit/zone/new\n");
    assert!(run(&m.local, &["status", "--porcelain", "--", "kit/zone/new"]).is_empty());
    let start = read_op_log(&m.f.common).unwrap().records.len();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(fs::read(m.folder.join("kit/zone/new")).unwrap(), b"new path bytes\n");
    assert_eq!(fs::read(m.folder.join("local-ignored")).unwrap(), b"unrelated ignored bytes stay\n");
    assert_move_op(&read_op_log(&m.f.common).unwrap().records[start..], &m.f.head, &m.new);
    let after = m.observe();
    m.move_saved(true).unwrap();
    assert_eq!(m.observe(), after);
}
