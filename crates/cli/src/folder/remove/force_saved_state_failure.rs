use std::path::Path;

use wuji_types::{SnapshotError, SnapshotTarget};

use super::saved_state_failure;
use verbs::report::{failure_report, Report};

pub(crate) fn force_saved_state_failure(target: &SnapshotTarget, error: SnapshotError, own: Option<&Path>) -> Report {
    match error {
        SnapshotError::UnbornHead { .. } => Report {
            next: "commit its work in the folder with git (ccwuji save also needs a first commit), then repeat".to_string(),
            ..failure_report("folder", "Wuji cannot snapshot a folder with no commit yet, so nothing was removed")
        },
        other => saved_state_failure(target, other, own),
    }
}
