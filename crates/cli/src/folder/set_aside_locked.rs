//! Runs a `ccwuji folder` act that sets folders aside (remove, remove --drop, keep, drop) under its lock, then
//! deletes or leaves those folders and says so in the report (SPEC-cli 05 folder remove, keep, drop).
//! No unit test: it takes a real lock and runs folders' finish_set_aside. The answer after the lock is
//! set_aside_answer's, which set_aside_answer_tests cover by its branches, and with_set_aside_left_tests cover the
//! lines and field it adds; the folder_runs set_aside_* tests cover the released path through the binary, and two
//! cover a release that fails (a git shim removes the lock file). set_aside_remove_tests'
//! set_aside_remove_failed_lock_release_and_sweep: the act's line then the release's, the set-aside folder named and
//! kept, next ending ", then ccwuji sweep", and the sweep that deletes it. set_aside_keep_move_tests'
//! set_aside_keep_move_refused_and_lock_release_failed: keep's refused move answers (exit 3, its lines and owner) with
//! both set-aside folders named and kept, its next then ccwuji sweep, and the sweep that deletes them.

use std::path::Path;

use folders::{finish_set_aside, SetAside};
use gitio::Git;
use oplog::{KillPidProbe, LockName};

use super::set_aside_answer;
use crate::lock::locked_act_waiting;
use crate::report::Report;

/// `act` under `lock` after recover (locked_act_waiting, with KillPidProbe), keyed by `key`. When `act` succeeds its set-aside
/// folders and a copy of its report are kept here, since locked_act_waiting answers only the release's report when the
/// release fails; set_aside_answer then decides, with finish_set_aside to delete the folders once the lock is
/// released. `as_list` is with_set_aside_left's: set_aside_left a list (keep, drop) or an object or null (remove,
/// --drop).
#[allow(clippy::too_many_arguments)]
pub fn set_aside_locked(
    git: &Git,
    common: &Path,
    lock: &LockName,
    key: &str,
    wait: std::time::Duration,
    verb: &str,
    as_list: bool,
    act: impl FnOnce() -> Result<(Report, Vec<SetAside>), Report>,
) -> Report {
    let mut set_aside = Vec::new();
    let mut acted = None;
    let done = locked_act_waiting(git, common, lock, key, wait, &KillPidProbe, verb, || {
        let (report, folders) = act()?;
        set_aside = folders;
        acted = Some(report.clone());
        Ok(report)
    });
    set_aside_answer(done, acted, &set_aside, as_list, finish_set_aside)
}
