// codechi:test zut
//! saved_state_failure: an unborn HEAD in an attempt folder's next names its try branch; in a request folder it keeps
//! snapshot_failure's next. Errors are built as data, as attempt_head_next_tests does.

use std::path::PathBuf;

use wuji_types::{SnapshotError, SnapshotTarget};

use super::saved_state_failure;

#[test]
fn saved_state_failure_names_the_try_branch_for_an_attempt() {
    let target = |attempt| SnapshotTarget::Request {
        zone: "core".to_string(),
        request: "task".to_string(),
        attempt,
        actor: "harness".to_string(),
    };
    let rows = [
        (Some(1), "check out the branch try/core/task/1 in the attempt's folder, then repeat the same command"),
        (None, "check out the request's branch in the folder, then repeat the same command"),
    ];
    for (attempt, next) in rows {
        let error = SnapshotError::UnbornHead { folder: PathBuf::from("/w/fix") };
        assert_eq!(saved_state_failure(&target(attempt), error).next, next, "{attempt:?}");
    }
}
