use crate::contract::LogOwner;
use crate::LogOps;
use std::time::Duration;
use wuji_types::LockName;

pub fn free_lock_runs_the_work_and_is_free_after<O: LogOwner>(make: impl Fn() -> O) {
    let owner = make();
    let log = owner.log();
    for (key, value) in [("first", 17), ("second", 23)] {
        assert_eq!(log.with_lock_waiting(&LockName::Land, key, Duration::ZERO, || Ok::<_, ()>(value)).unwrap(), value);
    }
}
