use wuji_types::{FolderError, SetAsideLeft};

use super::set_aside_line;
use verbs::report::Report;
use crate::upkeep::folders_error_report;

pub fn uninit_set_aside_failure_report(
    error: &FolderError,
    hooks: usize,
    folders: usize,
    left: &[SetAsideLeft],
    guard: Option<String>,
) -> Report {
    let mut report = folders_error_report("uninit", error);
    report.lines.push("the set-aside folders were not swept".into());
    report.lines.extend(left.iter().map(set_aside_line));
    report.lines.push(format!(
        "removed the guard's {hooks} hooks and {folders} folders; the branches, refs and state are kept"
    ));
    report.lines.extend(guard);
    report.next = "fix what it names, then ccwuji uninit again".into();
    report
}
