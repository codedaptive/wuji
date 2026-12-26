use std::path::Path;

use wuji_types::SnapshotError;
use wuji_types::OplogError;

use crate::lock::scoped_lock_report;
use crate::report::{
    commit_signing_report, failure_report, index_not_set_lines, own_git_folder_gone, repeat_head_refusal,
    snapshot_git_error, Holder, Report,
};

pub fn snapshot_failure(verb: &str, error: SnapshotError, holder: Holder, own: Option<&Path>) -> Report {
    let gone = own_git_folder_gone(verb, own, snapshot_git_error(&error), index_not_set_lines(&error));
    if let Some(report) = gone {
        return report;
    }
    match error {
        SnapshotError::UnbornHead { .. } | SnapshotError::DetachedHead { .. } => {
            repeat_head_refusal(verb, vec![error.to_string()], holder)
        }
        SnapshotError::Oplog(OplogError::Lock(lock)) => scoped_lock_report(verb, &lock, "the snapshot did not run"),
        SnapshotError::Git(ref git) => commit_signing_report(verb, git, None)
            .unwrap_or_else(|| failure_report(verb, &error.to_string())),
        _ => failure_report(verb, &error.to_string()),
    }
}
