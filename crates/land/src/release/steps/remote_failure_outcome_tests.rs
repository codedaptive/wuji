use wuji_types::GitError;

use super::RemoteFailure;
use crate::release::plan::{ReleaseError, ReleaseOutcome};

#[test]
fn remote_failure_outcome_answers_unreachable_and_returns_a_git_error_as_it_is() {
    let unreachable = RemoteFailure::Unreachable { remote: "origin".to_string() };
    let want = ReleaseOutcome::RemoteUnreachable { remote: "origin".to_string() };
    assert_eq!(unreachable.outcome().unwrap(), want, "unreachable");

    let error = GitError { args: vec!["fetch".to_string()], code: Some(1), stderr: "fatal: no\n".to_string() };
    match RemoteFailure::Git(error.clone()).outcome() {
        Err(ReleaseError::Git(got)) => assert_eq!(got, error, "git error"),
        other => panic!("git error: got {other:?}"),
    }
}
