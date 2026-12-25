// codechi:test zut

use folders::FolderError;
use wuji_types::{LockError, OplogError};

use super::folder_lock_fault_line;

#[test]
fn only_a_bad_folder_lock_name_has_a_fault_line() {
    let rows = [
        (
            FolderError::Lock(LockError::BadName("x/y".into())),
            Some("the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, \
                  so this is a Wuji fault; nothing ran"),
        ),
        (FolderError::Lock(LockError::HostUnknown("no hostname".into())), None),
        (FolderError::DiskProbe { path: "/r".into(), reason: "unavailable".into() }, None),
        (
            FolderError::Oplog(OplogError::Lock(LockError::BadName("x/y".into()))),
            Some("the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, \
                  so this is a Wuji fault; nothing ran"),
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(folder_lock_fault_line(&error).as_deref(), expected, "{error:?}");
    }
}
