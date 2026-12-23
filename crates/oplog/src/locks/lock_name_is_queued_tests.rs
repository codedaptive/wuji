// codechi:test zut
use super::lock_name_is_queued;
use wuji_types::LockName;

#[test]
fn is_queued_for_each_name() {
    for (name, expected) in [
        (LockName::Join("z".into()), true),
        (LockName::Folder("f".into()), true),
        (LockName::Folders, true),
        (LockName::Land, false),
        (LockName::Rename, false),
        (LockName::Oplog, false),
    ] {
        assert_eq!(lock_name_is_queued(&name), expected, "{name:?}");
    }
}
