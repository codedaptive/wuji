// codechi:test zit
use super::move_support::{MoveFixture, ACTOR};
use crate::support::folder_log;
use folders::{move_folder_with_receipts, FolderError};
use wuji_types::{LockError, LockName, LockRecord, OplogError};

#[test]
fn held_oplog_refuses_before_folder_move_and_leaves_state_unchanged() {
    let m = MoveFixture::new();
    let before = m.observe();
    let holder = LockRecord {
        start: None, pid: 42, host: "other-host".into(), key: "held-folder-move-oplog".into(), since: 100,
    };
    m.f.log.hold_lock(&LockName::Oplog, holder.clone());
    let result = move_folder_with_receipts(
        m.f.git, folder_log!(m.f), &m.folder, &m.f.head, &m.new, true, ACTOR, None, &|_| false, crate::FOLDERS_WAIT,
    );
    match result {
        Err(FolderError::Oplog(OplogError::Lock(LockError::Held { holder: actual, .. }))) => {
            assert_eq!(actual, holder);
        }
        other => panic!("expected held oplog refusal: {other:?}"),
    }
    assert_eq!(m.observe(), before);
}
