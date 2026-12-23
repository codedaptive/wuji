use crate::contract::LogOwner;
use crate::LogOps;
use std::time::Duration;
use wuji_types::{HeldLockError, LockError, LockName};

pub fn held_lock_answers_its_holder<O: LogOwner, H>(make: impl Fn() -> O, hold: H)
where
    H: Fn(&O, &O::Log<'_>, &LockName, &str),
{
    let owner = make();
    let log = owner.log();
    hold(&owner, &log, &LockName::Land, "other-holder");
    let result = log.with_lock_waiting(&LockName::Land, "ours", Duration::ZERO, || -> Result<(), ()> {
        panic!("work ran under another holder's lock")
    });
    assert!(matches!(result, Err(HeldLockError::Lock(LockError::Held { holder, .. }))
        if holder.key == "other-holder"));
}
