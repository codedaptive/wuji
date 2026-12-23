use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use std::time::Duration;
use wuji_types::{HeldLockError, LockError, LockName};

#[test]
fn with_lock_notifying() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let mut notified = Vec::new();
    let result = log.with_lock_waiting(&LockName::Land, "first", Duration::ZERO, || {
        let busy = log.with_lock_notifying(&LockName::Land, "second", Duration::from_secs(60),
            |holder| notified.push(holder.key.clone()), || -> Result<(), ()> { panic!() });
        assert!(matches!(busy, Err(HeldLockError::Lock(LockError::Held { .. }))));
        Err::<(), _>(17)
    });
    assert_eq!(notified, ["first"]);
    assert!(matches!(result, Err(HeldLockError::Work(17))));
    assert!(log.with_lock_waiting(&LockName::Land, "third", Duration::ZERO, || Ok::<_, ()>(())).is_ok());
}
