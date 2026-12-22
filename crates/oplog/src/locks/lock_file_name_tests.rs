// codechi:test zut

use super::{lock_file_name, LockError, LockName};

#[test]
fn land_is_land_lock() {
    assert_eq!(lock_file_name(&LockName::Land).unwrap(), "land.lock");
}

#[test]
fn rename_is_rename_lock() {
    assert_eq!(lock_file_name(&LockName::Rename).unwrap(), "rename.lock");
}

#[test]
fn folders_is_folders_lock() {
    assert_eq!(lock_file_name(&LockName::Folders).unwrap(), "folders.lock");
    assert_eq!(
        lock_file_name(&LockName::Join("folders".to_string())).unwrap(),
        "join-folders.lock"
    );
}

#[test]
fn folder_is_folder_id_lock() {
    assert_eq!(
        lock_file_name(&LockName::Folder("wo-1".to_string())).unwrap(),
        "folder-wo-1.lock"
    );
}

#[test]
fn folder_id_with_slash_is_refused() {
    assert!(matches!(
        lock_file_name(&LockName::Folder("a/b".to_string())),
        Err(LockError::BadName(_))
    ));
}

#[test]
fn oplog_is_oplog_lock() {
    assert_eq!(lock_file_name(&LockName::Oplog).unwrap(), "oplog.lock");
    assert_eq!(
        lock_file_name(&LockName::Join("oplog".to_string())).unwrap(),
        "join-oplog.lock"
    );
}

#[test]
fn join_is_join_zone_lock() {
    assert_eq!(
        lock_file_name(&LockName::Join("zone-a".to_string())).unwrap(),
        "join-zone-a.lock"
    );
    assert_eq!(
        lock_file_name(&LockName::Join("Z_9.v2".to_string())).unwrap(),
        "join-Z_9.v2.lock"
    );
}
