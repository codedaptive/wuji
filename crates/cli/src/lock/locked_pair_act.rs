//! Runs a verb's act under two oplog locks taken in order, after recover.
//! Shell API: `ccwuji squash` (run_squash) and its `--fix` and `--without` forms (run_squash_part) call it: they hold
//! `land`, then `join-<zone>`, since the zone may move while the squash is cut and a paused zone is refused under it.
//! No unit test: it takes real lock files and runs git and the op log; lock_report_tests and
//! oplog_report_tests cover what it reports. The integration tests
//! crates/cli/tests/land_runs/run_squash_part_tests.rs (squash_part_land_lock_busy, squash_part_join_lock_busy)
//! cover, with the ccwuji binary as a child process in a throwaway repository: either lock held by a live pid is
//! exit 4, and the act does not run.

use std::path::Path;

use gitio::Git;
use oplog::{recover, with_lock, HeldLockError, LockName, PidProbe};

use super::{lock_report, oplog_report};
use crate::moot::note_recovered;
use crate::report::Report;

/// Holds `first`, then `second`, under `common`, both recording `key` as the holder's op key, runs oplog recover
/// once with both held (keeping the records it closed for the MOOT-aware mode, moot's note_recovered), then `act`. A refusal of either lock is lock_report; recover or the op log failing is
/// oplog_report, so the op log's own lock held is busy (exit 4) like any lock; `act`'s own report comes back as it
/// is. Both locks are released however it ends: `second` first, then `first`.
#[allow(clippy::too_many_arguments)] // locked_act's seven inputs plus the second lock, each a distinct input
pub fn locked_pair_act<T>(
    git: &Git,
    common: &Path,
    first: &LockName,
    second: &LockName,
    key: &str,
    pids: &dyn PidProbe,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    with_lock(git, common, first, key, pids, || {
        with_lock(git, common, second, key, pids, || {
            note_recovered(&recover(git, common).map_err(|error| oplog_report(verb, &error))?);
            act()
        })
        .map_err(|error| held_report(verb, error))
    })
    .map_err(|error| held_report(verb, error))
}

/// The report for one with_lock's error: the lock's refusal, the op log's (oplog_report), or the work's own report.
fn held_report(verb: &str, error: HeldLockError<Report>) -> Report {
    match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    }
}
