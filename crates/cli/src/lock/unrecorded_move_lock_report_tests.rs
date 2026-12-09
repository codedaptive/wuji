//! unrecorded_move_lock_report: a held or taken-over op log lock is busy naming its holder and a contended one is busy
//! with no holder, each saying the files moved but the branch and the op log did not; a file system error is a failure.

use std::path::PathBuf;

use oplog::{LockError, LockRecord};

use super::unrecorded_move_lock_report;
use crate::report::{ExitCode, OutValue, Report};

fn holder() -> LockRecord {
    LockRecord { pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 }
}

#[test]
fn a_busy_lock_says_the_branch_and_op_log_did_not_move_and_a_failure_is_unchanged() {
    let held = LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: holder(),
        removed_guards: Vec::new(),
    };
    let takeover = LockError::TakeoverInProgress {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: holder(),
        removed_guards: Vec::new(),
    };
    let contended =
        LockError::Contended { path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"), removed_guards: Vec::new() };
    let io = LockError::Io {
        path: PathBuf::from("/r/.git/wuji/locks"),
        source: std::io::Error::other("disk full"),
        removed_guards: Vec::new(),
    };
    assert_eq!(
        unrecorded_move_lock_report("join", &held),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec!["the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since \
                         1763100000 (unix seconds); the folder's files and index moved to the new tip, but its branch \
                         did not move and the op log did not record the move"
                .to_string()],
            owner: Some("pid 4242 on build-7".to_string()),
            next: "repeat the same command later".to_string(),
            fields: vec![
                ("holder_pid".to_string(), OutValue::Number(4242)),
                ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
                ("since".to_string(), OutValue::Number(1_763_100_000)),
            ],
        },
        "held"
    );
    assert_eq!(
        unrecorded_move_lock_report("join", &takeover),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec!["a takeover of the lock is in progress: /r/.git/wuji/locks/oplog.lock is held by pid 4242 on \
                         build-7 for op join-a1b2 since 1763100000 (unix seconds); the folder's files and index moved \
                         to the new tip, but its branch did not move and the op log did not record the move"
                .to_string()],
            owner: Some("pid 4242 on build-7".to_string()),
            next: "repeat the same command later".to_string(),
            fields: vec![
                ("holder_pid".to_string(), OutValue::Number(4242)),
                ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
                ("since".to_string(), OutValue::Number(1_763_100_000)),
            ],
        },
        "takeover in progress"
    );
    assert_eq!(
        unrecorded_move_lock_report("join", &contended),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec!["the lock /r/.git/wuji/locks/oplog.lock kept changing hands; the folder's files and index moved \
                         to the new tip, but its branch did not move and the op log did not record the move"
                .to_string()],
            owner: None,
            next: "repeat the same command later".to_string(),
            fields: Vec::new(),
        },
        "contended"
    );
    let failed = unrecorded_move_lock_report("join", &io);
    assert_eq!(
        (failed.exit, failed.outcome.as_str(), failed.next.as_str()),
        (ExitCode::Failure, "failed", "repeat the same command"),
        "io"
    );
}
