// codechi:test zut
use super::LockName;

#[test]
fn queued_names() {
    for (name, expected) in [
        (LockName::Oplog, false),
        (LockName::Land, false),
        (LockName::Rename, false),
        (LockName::Folders, true),
        (LockName::Folder("wo-1".into()), true),
        (LockName::Join("z".into()), true),
    ] {
        assert_eq!(name.is_queued(), expected, "{name:?}");
    }
}
