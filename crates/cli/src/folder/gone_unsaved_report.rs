//! The report of a `ccwuji folder remove <path>` refused because the folder is gone and its last snapshot holds work
//! its branch lacks (folders' NotRemovedUnsaved for a gone folder; SPEC-cli 05 folder remove).

use std::path::Path;

use crate::report::{ExitCode, Report};

/// Exit 3, outcome "refused": `<path> is gone, and its last snapshot holds work its branch lacks`, then "nothing
/// changed". The owner is the request, `<zone>/<request>`; next is the --drop that removes the folder and keeps the
/// snapshot, since there are no files left to save.
pub fn gone_unsaved_report(path: &Path, zone: &str, request: &str) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("{} is gone, and its last snapshot holds work its branch lacks", path.display()),
            "nothing changed".to_string(),
        ],
        owner: Some(format!("{zone}/{request}")),
        next: format!("ccwuji folder remove {} --drop --actor <name>", path.display()),
        fields: Vec::new(),
    }
}
