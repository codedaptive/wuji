//! saved_state_report: the report of a folder_saved_state read that failed, for a verb that reads a folder's saved
//! state (ccwuji status, ccwuji disk). saved_state_report_tests covers each arm.

use wuji_types::SnapshotError;

use verbs::report::{attempt_head_next, failure_report, head_refusal, repeat_head_refusal, Holder, Report};
use crate::save::save_error_report;

pub fn saved_state_report(
    error: &SnapshotError,
    request: &str,
    zone: &str,
    verb: &str,
    attempt_branch: Option<&str>,
) -> Report {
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
