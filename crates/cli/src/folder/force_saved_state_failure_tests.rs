// codechi:test zut
use std::path::PathBuf;

use wuji_types::{SnapshotError, SnapshotTarget};

use verbs::report::ExitCode;
use super::{force_saved_state_failure, saved_state_failure};

#[test]
fn force_saved_state_failure_reports_each_snapshot_error() {
    let target = SnapshotTarget::Request {
        zone: "core".into(), request: "task".into(), attempt: None, actor: "harness".into(),
    };
    let rows: [(&str, fn() -> SnapshotError); 3] = [
        ("unborn", || SnapshotError::UnbornHead { folder: PathBuf::from("/w/fix") }),
        ("detached", || SnapshotError::DetachedHead { folder: PathBuf::from("/w/fix") }),
        ("bad target", || SnapshotError::BadTarget { reason: "invalid request".into() }),
    ];
    for (name, error) in rows {
        let report = force_saved_state_failure(&target, error());
        if name == "unborn" {
            assert_eq!(report.exit, ExitCode::Failure, "{name}");
            assert_eq!(report.outcome, "failed", "{name}");
            assert_eq!(report.lines, ["Wuji cannot snapshot a folder with no commit yet, so nothing was removed"], "{name}");
            assert_eq!(report.next, "commit its work in the folder with git (ccwuji save also needs a first commit), then repeat", "{name}");
        } else {
            let expected = saved_state_failure(&target, error());
            assert_eq!(report.exit, expected.exit, "{name}");
            assert_eq!(report.outcome, expected.outcome, "{name}");
            assert_eq!(report.lines, expected.lines, "{name}");
            assert_eq!(report.next, expected.next, "{name}");
        }
    }
}
