//! The report of a `ccwuji folder` sub-verb whose set-aside teardown (remove_set_aside, keep_set_aside,
//! drop_attempts_set_aside) folders refused or failed (SPEC-cli 05 folder remove, keep, drop).

use folders::FolderError;

use super::{folder_error_report, folder_refusal};
use crate::report::{failure_report, Report};

/// MoveRefused (the teardown refusing a folder whose changes only git's status sees) is answered as StepRefused is:
/// failure_report's exit 5 with the line `ccwuji folder <sub>: <path> was not removed: local changes are in the way
/// at <paths>` and folder_refusal's next for StepRefused. Every other error is folder_error_report's.
pub fn not_removed_report(sub: &str, error: &FolderError) -> Report {
    let FolderError::MoveRefused { path, paths } = error else {
        return folder_error_report(sub, error);
    };
    let paths: Vec<String> = paths.iter().map(|path| path.display().to_string()).collect();
    let line = format!(
        "ccwuji folder {sub}: {} was not removed: local changes are in the way at {}",
        path.display(),
        paths.join(", ")
    );
    let report = failure_report("folder", &line);
    match folder_refusal(&FolderError::StepRefused { why: String::new() }) {
        Some((_, next)) => Report { next, ..report },
        None => report,
    }
}
