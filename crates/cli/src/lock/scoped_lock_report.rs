use wuji_types::LockError;

use super::lock_report;
use crate::report::{rescoped_lines, Report};

pub(crate) fn scoped_lock_report(verb: &str, error: &LockError, did_not_run: &str) -> Report {
    let mut report = lock_report(verb, error);
    report.lines = rescoped_lines(report.lines, Some(did_not_run));
    report
}
