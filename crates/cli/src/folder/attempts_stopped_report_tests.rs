// codechi:test zut
use std::path::Path;

use folders::{AttemptsStopped, FolderError};
use oplog::LockError;

use super::attempts_stopped_report;
use crate::report::{ExitCode, Report};

#[test]
fn attempts_stopped_report_names_failed_checkouts_before_the_refusal_and_reports_lock_faults() {
    let fault = "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran";
    let rows = [
        (
            "bad refusal after checkout",
            AttemptsStopped {
                refusal: FolderError::Lock(LockError::BadName("x/y".into())),
                checkouts: vec![(1, FolderError::RemovedMeanwhile { folder: "/work/tries/try-1".into() })],
            },
            Report {
                verb: "folder".into(),
                exit: ExitCode::Failure,
                outcome: "failed".into(),
                lines: vec![
                    "the attempt folder /work/tries/try-1 was made, but its checkout failed: /work/tries/try-1: the folder was removed before this run's checkout; nothing changed".into(),
                    fault.into(),
                ],
                owner: None,
                next: "report this line".into(),
                fields: vec![],
            },
        ),
        (
            "bad refusal without checkouts",
            AttemptsStopped {
                refusal: FolderError::Lock(LockError::BadName("x/y".into())),
                checkouts: vec![],
            },
            Report {
                verb: "folder".into(),
                exit: ExitCode::Failure,
                outcome: "failed".into(),
                lines: vec![fault.into()],
                owner: None,
                next: "report this line; nothing changed".into(),
                fields: vec![],
            },
        ),
        (
            "checkout fault before missing request branch",
            AttemptsStopped {
                refusal: FolderError::RequestBranchMissing { branch: "req/core/task".into() },
                checkouts: vec![(2, FolderError::Lock(LockError::BadName("x/y".into())))],
            },
            Report {
                verb: "folder".into(),
                exit: ExitCode::Failure,
                outcome: "failed".into(),
                lines: vec![
                    "the attempt folder /work/tries/try-2 was made, but its checkout failed: the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran".into(),
                    "request branch req/core/task does not exist".into(),
                ],
                owner: None,
                next: "report this line".into(),
                fields: vec![],
            },
        ),
    ];
    for (name, stopped, expected) in rows {
        assert_eq!(attempts_stopped_report(Path::new("/work/tries"), &stopped), expected, "row {name}");
    }
}
