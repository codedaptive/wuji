use oplog::LockError;

use super::{lock_report, scoped_lines};
use crate::report::Report;

pub(crate) fn scoped_lock_report(verb: &str, error: &LockError, did_not_run: &str) -> Report {
    let mut report = lock_report(verb, error);
    report.lines = scoped_lines(report.lines, did_not_run);
    report
}
