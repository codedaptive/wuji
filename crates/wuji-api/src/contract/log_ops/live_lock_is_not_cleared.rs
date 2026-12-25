use crate::contract::LogOwner;
use crate::LogOps;
use wuji_types::{HeldLockError, LockError, LockName};

pub fn live_lock_is_not_cleared<O: LogOwner, H>(make: impl Fn() -> O, hold: H)
where
    H: Fn(&O, &O::Log<'_>, &LockName, &str),
{
    let owner = make();
    let log = owner.log();
    hold(&owner, &log, &LockName::Land, "other-holder");
    assert!(matches!(log.clear_dead_locks(&[]), Err(LockError::Held { holder, .. })
        if holder.key == "other-holder"));
    assert!(log.clear_dead_locks(&[LockName::Land]).unwrap().is_empty());
    let result = log.with_lock(&LockName::Land, "ours", || -> Result<(), ()> {
        panic!("work ran under another holder's lock")
    });
    assert!(matches!(result, Err(HeldLockError::Lock(LockError::Held { holder, .. }))
        if holder.key == "other-holder"));
}
