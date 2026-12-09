//! The report of a lock refusal met part way through a verb, when something before the lock may already have run.
//! Shell API: move_refusal_report (the folder move during `ccwuji join`), undo_error_report, rename_error_report,
//! snapshot_step_failure, sweep_build_failure_report, integration_move_lock_report, push_lock_report and
//! unrecorded_move_lock_report call it.

use oplog::LockError;

use super::lock_report;
use crate::report::Report;

/// lock_report(verb, error) with each line's closing "; nothing ran" made "; {did_not_run}"; a line without that
/// ending is kept as is, and every other field is lock_report's.
pub(crate) fn scoped_lock_report(verb: &str, error: &LockError, did_not_run: &str) -> Report {
    let mut report = lock_report(verb, error);
    report.lines = report
        .lines
        .into_iter()
        .map(|line| match line.strip_suffix("; nothing ran") {
            Some(head) => format!("{head}; {did_not_run}"),
            None => line,
        })
        .collect();
    report
}
