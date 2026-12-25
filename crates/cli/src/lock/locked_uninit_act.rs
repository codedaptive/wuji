use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{with_lock_notifying, KillPidProbe, LockRequest};
use wuji_types::{HeldLockError, LockName};

use super::{lock_report, locked_act_waiting, oplog_report};
use crate::report::Report;

#[allow(clippy::too_many_arguments)]
pub fn locked_uninit_act<T>(
    git: &Git,
    common: &Path,
    zones: &[String],
    key: &str,
    folders_wait: Duration,
    join_wait: Duration,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    let mut sorted = zones.to_vec();
    sorted.sort();
    sorted.dedup();
    let mut names = std::iter::once(LockName::Land).chain(sorted.into_iter().map(LockName::Join));
    hold(git, common, &mut names, key, join_wait, verb, || {
        locked_act_waiting(
            git,
            common,
            &LockName::Folders,
            key,
            folders_wait,
            &KillPidProbe,
            verb,
            None,
            act,
        )
    })
}

fn hold<T>(
    git: &Git,
    common: &Path,
    names: &mut impl Iterator<Item = LockName>,
    key: &str,
    join_wait: Duration,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    let Some(name) = names.next() else { return act() };
    with_lock_notifying(
        LockRequest { common, name: &name, key, wait: join_wait, pids: &KillPidProbe },
        super::waiting(&name),
        || hold(git, common, names, key, join_wait, verb, act),
    )
    .map_err(|error| match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    })
}
