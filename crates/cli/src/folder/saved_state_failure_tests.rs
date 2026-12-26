// codechi:test zut

use std::path::Path;

use verbs::report::ExitCode;
use wuji_types::{GitError, SnapshotError, SnapshotTarget};

use super::saved_state_failure;

#[test]
fn saved_state_failure_names_the_try_branch_for_an_attempt() {
    let target = |attempt| SnapshotTarget::Request {
        zone: "core".to_string(),
        request: "task".to_string(),
        attempt,
        actor: "harness".to_string(),
    };
    let own = Path::new("/w/fix");
    let unborn = || SnapshotError::UnbornHead { folder: own.to_path_buf() };
    let rows = [
        (
            Some(1),
            unborn(),
            None,
            Some("check out the branch try/core/task/1 in the attempt's folder, then repeat the same command"),
        ),
        (None, unborn(), None, Some("check out the request's branch in the folder, then repeat the same command")),
        (None, SnapshotError::Git(GitError::no_folder(own)), Some(own), None),
    ];
    for (attempt, error, folder, next) in rows {
        let report = saved_state_failure(&target(attempt), error, folder);
        if let Some(next) = next {
            assert_eq!(report.next, next, "{attempt:?}");
        } else {
            assert_eq!(report.outcome, "folder-gone");
            assert_eq!(report.exit, ExitCode::Refused);
        }
    }
}
