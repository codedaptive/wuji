// codechi:test rit
//! integration_move_lock_report: a held op log or folders lock is busy naming the holder, `done` first; any other error
//! is None.
//! Unit tests: lock::scoped_lock_report is pure and used directly.

use std::path::PathBuf;

use folders::FolderError;
use oplog::{LockError, LockRecord, OplogError};

use super::integration_move_lock_report;
use crate::report::{ExitCode, OutValue, Report};

fn held(path: &str) -> LockError {
    LockError::Held {
        path: PathBuf::from(path),
        holder: LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "land-c3d4".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    }
}

fn busy(line: &str) -> Option<Report> {
    Some(Report {
        verb: "publish".to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: vec!["integration is back at 1111111".to_string(), line.to_string()],
        owner: Some("pid 4242 on build-7".to_string()),
        next: "repeat the same command later".to_string(),
        fields: vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("land-c3d4".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
        ],
    })
}

#[test]
fn only_a_lock_refusal_is_reported() {
    let rows = vec![
        (
            "held op log lock",
            FolderError::Oplog(OplogError::Lock(held("/r/.git/wuji/locks/oplog.lock"))),
            busy(
                "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op land-c3d4 since \
                 1763100000 (unix seconds); the integration folder move did not run",
            ),
        ),
        (
            "held folders lock",
            FolderError::Lock(held("/r/.git/wuji/locks/folders.lock")),
            busy(
                "the lock /r/.git/wuji/locks/folders.lock is held by pid 4242 on build-7 for op land-c3d4 since \
                 1763100000 (unix seconds); the integration folder move did not run",
            ),
        ),
        (
            "bad folder lock name",
            FolderError::Lock(LockError::BadName("x/y".into())),
            Some(Report {
                verb: "publish".into(), exit: ExitCode::Failure, outcome: "failed".into(),
                lines: vec!["integration is back at 1111111".into(),
                    "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran".into()],
                owner: None, next: "report this line; nothing changed".into(), fields: Vec::new(),
            }),
        ),
        ("not a lock", FolderError::NotSaved { path: PathBuf::from("/w/integration") }, None),
    ];
    for (name, error, expected) in rows {
        assert_eq!(integration_move_lock_report("publish", "integration is back at 1111111", &error), expected, "{name}");
    }
}
