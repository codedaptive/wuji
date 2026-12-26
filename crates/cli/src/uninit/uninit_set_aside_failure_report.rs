use wuji_types::{FolderError, SetAsideLeft};

use super::set_aside_line;
use verbs::folder::partly_removed_report;
use verbs::report::Report;
use crate::upkeep::folders_error_report;

pub fn uninit_set_aside_failure_report(
    error: &FolderError,
    hooks: usize,
    folders: usize,
    left: &[SetAsideLeft],
    guard: Option<String>,
) -> Report {
    let mut lines = vec!["the set-aside folders were not swept".to_string()];
    lines.extend(left.iter().map(set_aside_line));
    lines.push(format!(
        "removed the guard's {hooks} hooks and {folders} folders; the branches, refs and state are kept"
    ));
    lines.extend(guard);
    if let FolderError::PartlyRemoved { path, .. } = error {
        let report = partly_removed_report("uninit", error, path);
        lines.extend(report.lines);
        return Report { lines, ..report };
    }
    let mut report = folders_error_report("uninit", error);
    report.lines.extend(lines);
    report.next = "fix what it names, then ccwuji uninit again".into();
    report
}
