use wuji_types::{FolderError, Oid};

use crate::join::move_refusal_report;
use verbs::report::{with_moved_first, ExitCode, Holder, Report};

const VERB: &str = "resolve";

pub fn resolve_move_refusal_report(
    error: &FolderError,
    snapshot_ref: &str,
    snapshot_commit: &Oid,
    before: Vec<String>,
    moved: Option<&str>,
    holder: Holder,
    changed_by: &str,
) -> Report {
    let FolderError::MoveRefused { paths, .. } = error else {
        return Report { verb: VERB.to_string(), ..move_refusal_report(error, before, moved, holder) };
    };
    let mut lines = with_moved_first(moved, before);
    lines.push(format!("the folder could not move; edits on paths {changed_by} changed stand in the way:"));
    lines.extend(paths.iter().map(|path| format!("  {}", path.display())));
    lines.push(format!("they are kept in {snapshot_ref} at {snapshot_commit}"));
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some(holder.folder_owner().to_string()),
        next: "put those files back to the folder's version, then ccwuji join".to_string(),
        fields: Vec::new(),
    }
}
