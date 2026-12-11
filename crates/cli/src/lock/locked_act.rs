//! Runs a verb's act under its oplog lock, after recover: locked_act_waiting with FOLDERS_WAIT_DEFAULT, so the
//! lock-to-report mapping, and keeping recover's closed records for the MOOT-aware mode, live in one place.
//! Shell API: `ccwuji folder` (run_folder's runners), `ccwuji join` (run_join), `ccwuji need` (run_need),
//! `ccwuji resolve` (run_resolve, run_zone_resolve), `ccwuji restore` (run_restore), `ccwuji save` (run_save),
//! `ccwuji guard` (run_guard_install, run_guard_status), `ccwuji withdraw` (run_withdraw),
//! `ccwuji rereview` (run_rereview), `ccwuji commit-files` (run_commit_files_zone, run_commit_files_integration),
//! `ccwuji back-out` (run_back_out), `ccwuji publish` (run_publish), `ccwuji would-merge` (run_would_merge),
//! `ccwuji bisect` (run_bisect), `ccwuji backup` (run_backup), `ccwuji restore-backup` (run_restore_backup),
//! `ccwuji land` (run_land), `ccwuji snapshot` (run_snapshot) and `ccwuji undo` (run_undo) call it, and so will
//! each later verb that moves a ref. None of them passes LockName::Folders, so the default bound is never waited
//! here; `ccwuji sweep`, which takes `folders`, calls locked_act_waiting with the binary's bound.
//! No unit test: it takes a real lock file and runs git and the op log; lock_report_tests and
//! oplog_report_tests cover what it reports. The integration tests
//! crates/cli/tests/save_join_runs/{recovery,joins}.rs cover, with the ccwuji binary as a
//! child process in a throwaway repository and `ccwuji join`: a lock held by a live pid is exit 4 naming the holder's
//! pid, host and since, and the act does not run; an open intent left in the op log is settled by recover before
//! the act runs; the lock file is gone after the act, whether it was done or refused; an act's refusal comes back
//! as its own report.

use std::path::Path;

use gitio::Git;
use oplog::{LockName, PidProbe};

use super::{locked_act_waiting, FOLDERS_WAIT_DEFAULT};
use crate::report::Report;

/// locked_act_waiting holding `name` under `common` with `key` as the holder's op key, waiting FOLDERS_WAIT_DEFAULT
/// for a held `folders`: a lock refusal is lock_report, recover or the op log failing oplog_report, and `act`'s own
/// report comes back as it is.
pub fn locked_act<T>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    pids: &dyn PidProbe,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    locked_act_waiting(git, common, name, key, FOLDERS_WAIT_DEFAULT, pids, verb, act)
}
