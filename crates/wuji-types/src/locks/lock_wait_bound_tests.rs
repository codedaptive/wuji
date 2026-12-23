// codechi:test zut
use std::time::Duration;

use super::{lock_wait_bound, LockName};

#[test]
fn lock_wait_bound_applies_each_locks_wait_policy() {
    let cases = [
        (LockName::Oplog, Duration::from_secs(0), Some(Duration::from_secs(10))),
        (LockName::Oplog, Duration::from_secs(60), Some(Duration::from_secs(10))),
        (LockName::Join("a".to_owned()), Duration::from_secs(7), Some(Duration::from_secs(7))),
        (LockName::Folders, Duration::from_secs(7), Some(Duration::from_secs(7))),
        (LockName::Folder("f".to_owned()), Duration::from_secs(7), Some(Duration::from_secs(7))),
        (LockName::Land, Duration::from_secs(7), None),
        (LockName::Rename, Duration::from_secs(7), None),
    ];
    for (name, wait, expected) in cases {
        assert_eq!(lock_wait_bound(&name, wait), expected, "{name:?}, wait {wait:?}");
    }
}
