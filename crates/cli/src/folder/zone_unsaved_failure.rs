use std::collections::BTreeSet;

use wuji_types::StatusPaths;

use crate::report::{failure_report, Report};

pub(crate) fn zone_unsaved_failure(status: &StatusPaths) -> Option<Report> {
    let paths: BTreeSet<_> = status.changed.iter().chain(&status.conflicted).chain(&status.untracked).collect();
    if paths.is_empty() {
        return None;
    }
    let mut report = failure_report(
        "folder",
        "Wuji cannot snapshot a zone folder's unsaved work, so nothing was removed",
    );
    for path in paths {
        report.lines.push(path.display().to_string());
    }
    report.next = "move its unsaved work out of the folder, then repeat".to_string();
    Some(report)
}
