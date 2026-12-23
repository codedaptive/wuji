// codechi:test zut
use super::{lock_file_name, LockName};
use crate::LockError;

#[test]
fn lock_file_name_names_each_lock_and_refuses_bad_ids() {
    let mut cases = vec![
        (LockName::Land, Ok("land.lock".to_owned())),
        (LockName::Rename, Ok("rename.lock".to_owned())),
        (LockName::Folders, Ok("folders.lock".to_owned())),
        (LockName::Oplog, Ok("oplog.lock".to_owned())),
        (
            LockName::Join("a".repeat(100)),
            Ok(format!("join-{}.lock", "a".repeat(100))),
        ),
        (
            LockName::Folder("a".repeat(100)),
            Ok(format!("folder-{}.lock", "a".repeat(100))),
        ),
    ];
    for id in ["", ".", "..", "a/b", "a\\b", "a\u{1}b", "é", &"a".repeat(101)] {
        cases.push((LockName::Join(id.to_owned()), Err(id.to_owned())));
        cases.push((LockName::Folder(id.to_owned()), Err(id.to_owned())));
    }
    for (name, expected) in cases {
        let actual = lock_file_name(&name);
        match expected {
            Ok(expected) => assert!(matches!(&actual, Ok(value) if value.as_str() == expected.as_str()), "{name:?}: expected {expected:?}, got {actual:?}"),
            Err(expected) => assert!(matches!(&actual, Err(LockError::BadName(value)) if value.as_str() == expected.as_str()), "{name:?}: expected BadName({expected:?}), got {actual:?}"),
        }
    }
}
