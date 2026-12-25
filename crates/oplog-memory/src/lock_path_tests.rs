use std::path::PathBuf;
use wuji_types::{LockError, LockName};

#[test]
fn lock_path() {
    for (name, expected) in [
        (LockName::Land, Ok(PathBuf::from("land.lock"))),
        (LockName::Join("gitio".into()), Ok(PathBuf::from("join-gitio.lock"))),
        (LockName::Join("a/b".into()), Err("a/b")),
    ] {
        let actual = crate::lock_path::lock_path(&name);
        match expected {
            Ok(path) => assert!(matches!(&actual, Ok(p) if *p == path), "{name:?}: expected {path:?}, got {actual:?}"),
            Err(bad) => assert!(
                matches!(&actual, Err(LockError::BadName(b)) if b == bad),
                "{name:?}: expected BadName({bad:?}), got {actual:?}"
            ),
        }
    }
}
