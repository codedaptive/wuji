use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{with_lock, HeldLockError, LockName, PidProbe};

use super::{lock_report, locked_act_waiting, oplog_report};
use crate::report::Report;

#[allow(clippy::too_many_arguments)]
pub fn locked_uninit_act<T>(
    git: &Git,
    common: &Path,
    zones: &[String],
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    let mut sorted = zones.to_vec();
    sorted.sort();
    sorted.dedup();
    let mut names = std::iter::once(LockName::Land).chain(sorted.into_iter().map(LockName::Join));
    hold(git, common, &mut names, key, pids, verb, || {
        locked_act_waiting(git, common, &LockName::Folders, key, folders_wait, pids, verb, act)
    })
}

fn hold<T>(
    git: &Git,
    common: &Path,
    names: &mut impl Iterator<Item = LockName>,
    key: &str,
    pids: &dyn PidProbe,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    let Some(name) = names.next() else { return act() };
    with_lock(git, common, &name, key, pids, || hold(git, common, names, key, pids, verb, act))
        .map_err(|error| match error {
            HeldLockError::Lock(error) => lock_report(verb, &error),
            HeldLockError::Oplog(error) => oplog_report(verb, &error),
            HeldLockError::Work(report) => report,
        })
}
