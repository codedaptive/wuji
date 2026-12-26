use std::path::Path;

use wuji_types::SnapshotError;
use wuji_types::OplogError;

use crate::lock::scoped_lock_report;

use super::{
    commit_signing_report, failure_report, git_folder_gone, index_not_set_lines, repeat_head_refusal,
    snapshot_error_detail, snapshot_git_error, with_moved_first, ExitCode, Holder, Report,
};

pub fn snapshot_step_failure(
    verb: &str,
    error: &SnapshotError,
    moved: Option<&str>,
    holder: Holder,
    own: Option<&Path>,
) -> Report {
    let gone = own
        .zip(snapshot_git_error(error))
        .and_then(|(own, git)| git_folder_gone(verb, git, own, with_moved_first(moved, index_not_set_lines(error))));
    let answered = gone.or_else(|| match error {
        SnapshotError::Git(git) => commit_signing_report(verb, git, moved),
        _ => None,
    });
    if let Some(report) = answered {
        return report;
    }
    if let SnapshotError::UnbornHead { .. } | SnapshotError::DetachedHead { .. } = error {
        return repeat_head_refusal(verb, with_moved_first(moved, vec![snapshot_error_detail(error)]), holder);
    }
    if let SnapshotError::Oplog(OplogError::Lock(lock)) = error {
        let report = scoped_lock_report(verb, lock, "the op that needed it moved nothing");
        let mut lines = with_moved_first(moved, report.lines);
        if report.exit != ExitCode::Failure {
            lines.push(BRANCH_STILL.to_string());
        }
        return Report { lines, ..report };
    }
    let left = step_left(error);
    let repeat = left.is_some();
    let mut lines = with_moved_first(moved, vec![snapshot_error_detail(error)]);
    lines.extend(left);
    if repeat {
        lines.push(format!("a repeat finishes the {verb} once the failure above is fixed"));
    }
    Report { lines, ..failure_report(verb, "") }
}

fn step_left(error: &SnapshotError) -> Option<String> {
    let left = match error {
        SnapshotError::Git(_) | SnapshotError::BranchMoved(_) => BRANCH_STILL,
        SnapshotError::Trailers(_) | SnapshotError::ChangeId(_) | SnapshotError::ChangeIdMissing { .. } => NO_COMMIT,
        SnapshotError::Oplog(_) => {
            "the snapshot ref and the branch may have moved, and an op may be left open; the next command that takes \
             the join lock settles it"
        }
        SnapshotError::IndexNotSet { .. } => return index_not_set_lines(error).pop(),
        _ => return None,
    };
    Some(left.to_string())
}

const NO_COMMIT: &str = "no save commit was written and the branch did not move; the snapshot ref may have moved";

const BRANCH_STILL: &str = "the branch did not move; the snapshot ref may have moved";
