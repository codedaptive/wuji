use std::time::Duration;

use verbs::lock::{oplog_report, scoped_lock_report};
use verbs::report::Report;
use wuji_api::LogOps;
use wuji_types::HeldLockError;

use super::ParentFollower;
use crate::lock::wait_notice;

const VERB: &str = "join";

pub(crate) fn with_followers_locked<L: LogOps, T>(
    log: &L,
    followers: &[ParentFollower],
    key: &str,
    wait: Duration,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    let Some((ParentFollower { lock, .. }, rest)) = followers.split_first() else {
        return act();
    };
    log.with_lock_notifying(lock, key, wait, |holder| wait_notice(lock, holder), || {
        with_followers_locked(log, rest, key, wait, act)
    })
    .map_err(|error| match error {
        HeldLockError::Lock(error) => scoped_lock_report(VERB, &error, "nothing was joined"),
        HeldLockError::Oplog(error) => oplog_report(VERB, &error),
        HeldLockError::Work(report) => report,
    })
}
