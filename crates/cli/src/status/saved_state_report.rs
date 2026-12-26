use std::path::Path;

use wuji_types::SnapshotError;

use verbs::report::{
    attempt_head_next, failure_report, git_folder_gone, head_refusal, index_not_set_lines, repeat_head_refusal,
    snapshot_git_error, Holder, Report,
};
use crate::save::save_error_report;

pub fn saved_state_report(
    error: &SnapshotError,
    request: &str,
    zone: &str,
    verb: &str,
    attempt_branch: Option<&str>,
    own: Option<&Path>,
) -> Report {
    let gone = own
        .zip(snapshot_git_error(error))
        .and_then(|(own, git)| git_folder_gone(verb, git, own, index_not_set_lines(error)));
    if let Some(report) = gone {
        return report;
    }
    match error {
        SnapshotError::Git(_) => failure_report(verb, "git failed while building the folder's tree"),
        SnapshotError::FileSize { path, .. } => {
            failure_report(verb, &format!("the size of {} could not be read", path.display()))
        }
        SnapshotError::BadTarget { .. } => {
            failure_report(verb, &format!("the snapshot ref of request {request} in zone {zone} cannot be named"))
        }
        SnapshotError::UnbornHead { .. } => match attempt_head_next(error, attempt_branch) {
            Some(next) => head_refusal(verb, vec![error.to_string()], &next),
            None => repeat_head_refusal(verb, vec![error.to_string()], Holder::Request),
        },
        _ => Report { verb: verb.to_string(), ..save_error_report(error, Holder::Request) },
    }
}
