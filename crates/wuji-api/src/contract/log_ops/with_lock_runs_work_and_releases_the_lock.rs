use crate::contract::LogOwner;
use crate::LogOps;
use wuji_types::LockName;

pub fn with_lock_runs_work_and_releases_the_lock<O: LogOwner>(make: impl Fn() -> O) {
    let owner = make();
    let log = owner.log();
    for (key, value) in [("first", 17), ("second", 23)] {
        assert_eq!(log.with_lock(&LockName::Land, key, || Ok::<_, ()>(value)).unwrap(), value);
    }
}
