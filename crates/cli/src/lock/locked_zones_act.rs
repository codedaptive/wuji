//! Runs a verb's act under `land` and the `join-<zone>` lock of each zone it would move, after recover; a zone
//! whose join lock is held by another holder is left out and handed to the act with its holder.
//! Shell API: `ccwuji after-publish` (run_after_publish) calls it, so neither a zone's move nor its folder's
//! interleaves with a join or a commit-files on that zone (SPEC-cli 06).
//! No unit test: it takes real lock files and runs git and the op log; lock_report_tests and
//! oplog_report_tests cover what it reports. The integration test
//! crates/cli/tests/across_kits/after_publish/guards.rs::held_join_lock_skips_that_zone_but_finishes_the_other
//! covers, with the ccwuji binary: a join lock held by a live pid leaves that zone and its folder as they were,
//! names the holder, and the other zone still moves.

use std::path::Path;

use gitio::Git;
use oplog::{recover, with_lock, HeldLockError, LockError, LockName, LockRecord, PidProbe};

use super::{lock_report, oplog_report};
use crate::moot::note_recovered;
use crate::report::{failure_report, Report};

/// What every lock of one run shares.
struct Locks<'a> {
    git: &'a Git,
    common: &'a Path,
    key: &'a str,
    pids: &'a dyn PidProbe,
    verb: &'a str,
}

/// Holds `land`, then `join-<zone>` for each of `zones` sorted by name with repeats dropped, each refusing at once
/// (oplog with_lock), all recording `key` as the holder's op key. A join lock refused as Held or
/// TakeoverInProgress leaves that zone out: it goes into the held list with its holder and the other zones go on.
/// Any other refusal, and a refused `land`, is lock_report. Then oplog recover runs once, with every lock taken
/// held, its closed records kept for the MOOT-aware mode (moot's note_recovered), and `act` runs with the held list in zone-name order. Recover or the op log failing is oplog_report, so
/// the op log's own lock held is busy (exit 4) like any lock; `act`'s own report comes back as it is. The locks are released in the reverse of the order they were taken.
pub fn locked_zones_act<T>(
    git: &Git,
    common: &Path,
    zones: &[String],
    key: &str,
    pids: &dyn PidProbe,
    verb: &str,
    act: impl FnOnce(&[(String, LockRecord)]) -> Result<T, Report>,
) -> Result<T, Report> {
    let mut sorted = zones.to_vec();
    sorted.sort();
    sorted.dedup();
    let locks = Locks { git, common, key, pids, verb };
    let mut act = Some(act);
    with_lock(git, common, &LockName::Land, key, pids, || hold_joins(&locks, &sorted, &mut Vec::new(), &mut act))
        .map_err(|error| held_report(verb, error))
}

/// Takes the join lock of the first of `zones`, then the rest under it; at the end, recover and the act. `act` is
/// Some until the act runs, so a refusal that comes back after it ran (a release) is never taken for a held zone.
fn hold_joins<T, F>(
    locks: &Locks,
    zones: &[String],
    held: &mut Vec<(String, LockRecord)>,
    act: &mut Option<F>,
) -> Result<T, Report>
where
    F: FnOnce(&[(String, LockRecord)]) -> Result<T, Report>,
{
    let Some((zone, rest)) = zones.split_first() else {
        note_recovered(&recover(locks.git, locks.common).map_err(|error| oplog_report(locks.verb, &error))?);
        return act.take().map_or_else(|| Err(failure_report(locks.verb, "the act already ran")), |act| act(held));
    };
    let name = LockName::Join(zone.clone());
    match with_lock(locks.git, locks.common, &name, locks.key, locks.pids, || hold_joins(locks, rest, held, act)) {
        Ok(value) => Ok(value),
        Err(HeldLockError::Lock(
            LockError::Held { holder, .. } | LockError::TakeoverInProgress { holder, .. },
        )) if act.is_some() => {
            held.push((zone.clone(), holder));
            hold_joins(locks, rest, held, act)
        }
        Err(error) => Err(held_report(locks.verb, error)),
    }
}

/// The report for one with_lock's error: the lock's refusal, the op log's (oplog_report), or the work's own report.
fn held_report(verb: &str, error: HeldLockError<Report>) -> Report {
    match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    }
}
