// codechi:test rit
//! A live oplog holder refuses a folder move before its files or branch change.
use super::move_support::{MoveFixture, ACTOR};
use folders::{move_folder_with_receipts, FolderError};
use oplog::{acquire_lock, host_name, release_lock, KillPidProbe, LockError, LockName, LockRecord, OplogError};

#[test]
fn held_oplog_refuses_before_folder_move_and_leaves_state_unchanged() {
    let m = MoveFixture::new();
    let before = m.observe();
    let holder = LockRecord {
        start: None,
        pid: std::process::id(), host: host_name().unwrap(), key: "held-folder-move-oplog".into(), since: 100,
    };
    let lock = acquire_lock(&m.f.common, &LockName::Oplog, &holder, &KillPidProbe).unwrap();
    let result = move_folder_with_receipts(&m.f.git, &m.folder, &m.f.head, &m.new, true, ACTOR, None, &|_| false, &KillPidProbe, crate::FOLDERS_WAIT);
    release_lock(&lock).unwrap();
    match result {
        Err(FolderError::Oplog(OplogError::Lock(LockError::Held { holder: actual, .. }))) => {
            assert_eq!(actual, holder);
        }
        other => panic!("expected held oplog refusal: {other:?}"),
    }
    assert_eq!(m.observe(), before);
}
