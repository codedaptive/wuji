//! integration_move_lock_report: a held lock of the folder or of the op log is busy naming its holder, `done` first;
//! the op log's says the files moved but the branch and the op log did not; any other folder error is None.

use std::path::PathBuf;

use folders::FolderError;
use gitio::GitError;
use oplog::{LockError, LockRecord, OplogError};

use super::integration_move_lock_report;
use crate::report::{ExitCode, OutValue, Report};

fn held() -> LockError {
    LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    }
}

#[test]
fn a_held_lock_is_busy_after_done_and_any_other_error_is_none() {
    let busy = |end: &str, next: &str| Report {
        verb: "back-out".to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: vec![
            "integration is back at 1111".to_string(),
            format!(
                "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since \
                 1763100000 (unix seconds); {end}"
            ),
        ],
        owner: Some("pid 4242 on build-7".to_string()),
        next: next.to_string(),
        fields: vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
        ],
    };
    let git = GitError { args: vec!["read-tree".to_string()], code: Some(128), stderr: "fatal".to_string() };
    let rows = [
        (
            "folder lock held",
            FolderError::Lock(held()),
            Some(busy("the integration folder move did not run", "repeat the same command later")),
        ),
        (
            "op log lock held",
            FolderError::Oplog(OplogError::Lock(held())),
            Some(busy(
                "the folder's files and index moved to the new tip, but its branch did not move and the op log did \
                 not record the move",
                "repeat the same command later: the repeat finds the files at the new tip and moves the branch",
            )),
        ),
        ("git failure", FolderError::Git(git), None),
    ];
    for (name, error, expected) in rows {
        assert_eq!(integration_move_lock_report("back-out", "integration is back at 1111", &error), expected, "{name}");
    }
}
