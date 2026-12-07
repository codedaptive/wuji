//! The report of a `ccwuji folder remove` that removed a request folder, present or gone (SPEC-cli 05).

use std::path::Path;

use folders::{FolderRecord, Removed};

use crate::report::{ExitCode, OutValue, Report};

/// Exit 0, outcome "removed". Present: the request folder at `path` (its request and zone from `record`) is removed,
/// with its branch and its snapshot ref. Gone: its folder was already gone, and its worktree entry, branch and
/// snapshot ref are removed. Fields: path, zone, request (null when the record names none), presence ("present" or
/// "gone"). Next: "nothing more for this request".
pub fn folder_removed_report(path: &Path, record: &FolderRecord, removed: &Removed) -> Report {
    let zone = &record.zone;
    let (line, presence) = match removed {
        Removed::Present => {
            let what = match record.request.as_deref() {
                Some(request) => format!("the request folder of request {request} in zone {zone}"),
                None => format!("the folder in zone {zone}"),
            };
            (format!("removed {what} at {}, with its branch and its snapshot ref", path.display()), "present")
        }
        Removed::Gone { .. } => (
            format!(
                "removed {}: its folder was already gone; its worktree entry, branch and snapshot ref are removed",
                path.display()
            ),
            "gone",
        ),
    };
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "removed".to_string(),
        lines: vec![line],
        owner: None,
        next: "nothing more for this request".to_string(),
        fields: vec![
            ("path".to_string(), OutValue::Text(path.display().to_string())),
            ("zone".to_string(), OutValue::Text(zone.clone())),
            ("request".to_string(), record.request.clone().map_or(OutValue::Null, OutValue::Text)),
            ("presence".to_string(), OutValue::Text(presence.to_string())),
        ],
    }
}
