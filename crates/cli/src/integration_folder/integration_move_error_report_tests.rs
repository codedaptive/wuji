// codechi:test zut

use std::path::Path;

use folders::FolderError;
use gitio::Oid;
use oplog::LockError;

use super::{integration_move_error_report, RefusedMoveNext};
use crate::report::ExitCode;

#[test]
fn integration_move_error_report_keeps_done_before_each_error() {
    let path = Path::new("/w/integration");
    let old = Oid::parse("1111111111111111111111111111111111111111").expect("a valid oid");
    let new = Oid::parse("2222222222222222222222222222222222222222").expect("a valid oid");
    let rows = [
        (FolderError::RemovedMeanwhile { folder: path.into() }, ExitCode::Refused, "refused"),
        (FolderError::Lock(LockError::BadName("x/y".into())), ExitCode::Failure, "failed"),
        (
            FolderError::MoveRefused { path: path.into(), paths: vec!["a.txt".into()] },
            ExitCode::Refused,
            "folder-not-moved",
        ),
    ];
    for (error, exit, outcome) in rows {
        let report = integration_move_error_report(
            "publish", "published", path, &old, &new, error, "ccwuji publish", RefusedMoveNext::Repeat,
        );
        assert_eq!(report.exit, exit, "{outcome}");
        assert_eq!(report.outcome, outcome);
        assert_eq!(report.lines[0], "published", "{outcome}");
        if outcome == "refused" {
            assert_eq!(
                report.lines[1],
                "/w/integration: the folder was removed before this run's checkout; nothing changed"
            );
            assert_eq!(report.next, "nothing to do: the folder is gone; ccwuji disk lists the folders that stand");
        }
    }
}
