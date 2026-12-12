// codechi:test zit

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
    let mut failures = Vec::new();
    for (id, expected) in [
        ("wo-1", "folder-wo-1.lock"),
        (".x", "folder-.x.lock"),
        ("a".repeat(100).as_str(), format!("folder-{}.lock", "a".repeat(100)).as_str()),
        ("a b~", "folder-a b~.lock"),
    ] {
        let result = lock_file_name(&LockName::Folder(id.to_string()));
        if !matches!(&result, Ok(got) if got == expected) {
            failures.push(format!("folder {id:?}: expected {expected:?}, got {result:?}"));
        }
    }
    for id in ["", "a".repeat(101).as_str(), "a/b", "a\\b", "a\0b", "a\nb", "a\tb", "a\x7fb", "é", "a\u{85}b", ".", ".."] {
        let result = lock_file_name(&LockName::Folder(id.to_string()));
        if !matches!(&result, Err(LockError::BadName(got)) if got == id) {
            failures.push(format!("folder {id:?}: expected BadName, got {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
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

#[test]
fn join_accepts_exactly_100_bytes() {
    let zone = "a".repeat(100);
    assert_eq!(
        lock_file_name(&LockName::Join(zone.clone())).unwrap(),
        format!("join-{zone}.lock")
    );
}

#[test]
fn join_refuses_bad_zones() {
    let long = "a".repeat(101);
    for zone in ["", "a/b", "..", ".x", "a\\b", "a\0b", "a b", long.as_str()] {
        match lock_file_name(&LockName::Join(zone.to_string())) {
            Err(LockError::BadName(got)) => assert_eq!(got, zone),
            other => panic!("zone {zone:?} gave {other:?}"),
        }
    }
}
