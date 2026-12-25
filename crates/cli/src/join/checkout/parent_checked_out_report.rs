use std::path::PathBuf;

use verbs::report::Report;

use crate::landing::checked_out_report;

pub(crate) fn parent_checked_out_report(parent: &str, paths: &[PathBuf]) -> Report {
    let mut report = checked_out_report("join", parent, paths);
    report.lines.truncate(paths.len());
    report
}
