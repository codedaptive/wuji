// codechi:test zut
use std::path::{Path, PathBuf};
use wuji_types::{GitError, SnapshotError, SnapshotTarget};
use verbs::report::{ExitCode, OutValue, Report};
use super::force_saved_state_failure;

#[test]
fn force_saved_state_failure_reports_each_snapshot_error() {
    let target = SnapshotTarget::Request {
        zone: "core".into(), request: "task".into(), attempt: None, actor: "harness".into(),
    };
    let rows = [
        ("unborn", SnapshotError::UnbornHead { folder: PathBuf::from("/w/fix") }, ExitCode::Failure, "failed", "Wuji cannot snapshot a folder with no commit yet, so nothing was removed", None, "commit its work in the folder with git (ccwuji save also needs a first commit), then repeat", vec![]),
        ("detached", SnapshotError::DetachedHead { folder: PathBuf::from("/w/fix") }, ExitCode::Refused, "refused", "HEAD of the folder /w/fix names no branch", Some("the folder's HEAD"), "check out the request's branch in the folder, then repeat the same command", vec![]),
        ("bad target", SnapshotError::BadTarget { reason: "invalid request".into() }, ExitCode::Failure, "failed", "the snapshot ref cannot be named: invalid request", None, "repeat the same command", vec![]),
        ("own", SnapshotError::Git(GitError::no_folder(Path::new("/w/fix"))), ExitCode::Refused, "folder-gone", "no folder at /w/fix; nothing changed", Some("whoever gave the folder"), "nothing to do here: there is no folder at /w/fix; ccwuji disk lists the folders that stand", vec![("folder".to_string(), OutValue::Text("/w/fix".to_string()))]),
        ("other", SnapshotError::Git(GitError::no_folder(Path::new("/w/other"))), ExitCode::Failure, "failed", "a git run failed: git: no exit code: no folder at /w/other", None, "repeat the same command", vec![]),
    ];
    for (case, error, exit, outcome, line, owner, next, fields) in rows {
        assert_eq!(force_saved_state_failure(&target, error, Some(Path::new("/w/fix"))), Report {
            verb: "folder".to_string(), exit, outcome: outcome.to_string(), lines: vec![line.to_string()],
            owner: owner.map(str::to_string), next: next.to_string(), fields,
        }, "{case}");
    }
}
