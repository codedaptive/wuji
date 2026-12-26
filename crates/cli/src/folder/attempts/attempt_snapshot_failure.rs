use wuji_types::SnapshotError;

use verbs::join::snapshot_failure;
use verbs::report::{head_refusal, Holder, Report};

const NEXT: &str = "repeat the same command";

pub(crate) fn attempt_snapshot_failure(verb: &str, branch: &str, error: SnapshotError) -> Report {
    match error {
        SnapshotError::UnbornHead { .. } => {
            let short = branch.strip_prefix("refs/heads/").unwrap_or(branch);
            head_refusal(verb, vec![error.to_string(), format!("the branch {short} no longer exists")], NEXT)
        }
        SnapshotError::DetachedHead { .. } => head_refusal(verb, vec![error.to_string()], NEXT),
        _ => snapshot_failure(verb, error, Holder::Request, None),
    }
}
