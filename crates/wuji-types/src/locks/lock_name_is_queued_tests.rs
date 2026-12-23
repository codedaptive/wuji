// codechi:test zut
use super::{lock_name_is_queued, LockName};

#[test]
fn lock_name_is_queued_classifies_each_variant() {
    let cases = [
        (LockName::Join("a".to_owned()), true),
        (LockName::Folder("f".to_owned()), true),
        (LockName::Folders, true),
        (LockName::Oplog, false),
        (LockName::Land, false),
        (LockName::Rename, false),
    ];
    for (name, expected) in cases {
        assert_eq!(lock_name_is_queued(&name), expected, "{name:?}");
    }
}
