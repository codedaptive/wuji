use std::path::Path;

use wuji_types::SnapshotError;

use super::save_error_report;
use verbs::report::{snapshot_step_failure, with_moved_first, Holder, Report};

pub(crate) fn save_step_failure(
    error: &SnapshotError,
    moved: Option<&str>,
    holder: Holder,
    own: Option<&Path>,
) -> Report {
    match error {
        SnapshotError::Git(_) | SnapshotError::Trailers(_) | SnapshotError::ChangeId(_) | SnapshotError::Oplog(_) => {
            snapshot_step_failure("save", error, moved, holder, own)
        }
        _ => {
            let report = save_error_report(error, holder);
            Report { lines: with_moved_first(moved, report.lines), ..report }
        }
    }
}
