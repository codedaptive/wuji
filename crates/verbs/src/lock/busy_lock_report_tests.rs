// codechi:test rit

use std::path::PathBuf;

use wuji_types::{LockError, LockRecord};

use super::{busy_lock_report, NOTHING_SET_ASIDE};
use crate::report::{ExitCode, OutValue, Report};

const SCOPE: &str = "an earlier step may already have run";

fn holder() -> LockRecord {
    LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 }
}

fn holder_fields() -> Vec<(String, OutValue)> {
    vec![
        ("holder_pid".to_string(), OutValue::Number(4242)),
        ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
        ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
        ("since".to_string(), OutValue::Number(1_763_100_000)),
    ]
}

#[test]
fn a_busy_lock_ends_with_the_scope_and_any_other_lock_error_is_lock_reports() {
    let rows = [
        (
            "folders held",
            "folder",
            NOTHING_SET_ASIDE,
            LockError::Held {
                path: PathBuf::from("/r/.git/wuji/locks/folders.lock"),
                holder: holder(),
                removed_guards: Vec::new(),
            },
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec!["the lock /r/.git/wuji/locks/folders.lock is held by pid 4242 on build-7 for op join-a1b2 \
                             since 1763100000 (unix seconds); nothing set aside"
                    .to_string()],
                owner: Some("pid 4242 on build-7".to_string()),
                next: "repeat the same command later".to_string(),
                fields: holder_fields(),
            },
        ),
        (
            "held",
            "publish",
            SCOPE,
            LockError::Held {
                path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
                holder: holder(),
                removed_guards: Vec::new(),
            },
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec!["the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 \
                             since 1763100000 (unix seconds); an earlier step may already have run"
                    .to_string()],
                owner: Some("pid 4242 on build-7".to_string()),
                next: "repeat the same command later".to_string(),
                fields: holder_fields(),
            },
        ),
        (
            "takeover in progress",
            "publish",
            SCOPE,
            LockError::TakeoverInProgress {
                path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
                holder: holder(),
                removed_guards: Vec::new(),
            },
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec!["a takeover of the lock is in progress: /r/.git/wuji/locks/oplog.lock is held by pid 4242 on \
                             build-7 for op join-a1b2 since 1763100000 (unix seconds); an earlier step may already have \
                             run"
                    .to_string()],
                owner: Some("pid 4242 on build-7".to_string()),
                next: "repeat the same command later".to_string(),
                fields: holder_fields(),
            },
        ),
        (
            "contended",
            "publish",
            SCOPE,
            LockError::Contended { path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"), removed_guards: Vec::new() },
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec!["the lock /r/.git/wuji/locks/oplog.lock kept changing hands; an earlier step may already \
                             have run"
                    .to_string()],
                owner: None,
                next: "repeat the same command later".to_string(),
                fields: Vec::new(),
            },
        ),
        (
            "bad name",
            "publish",
            SCOPE,
            LockError::BadName("../zone".to_string()),
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec!["the zone \"../zone\" cannot name a lock file; nothing ran".to_string()],
                owner: Some("the zones in the Wuji config".to_string()),
                next: "name zones with letters, digits, '-', '_' and '.', not starting with '.'".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    for (name, verb, scope, error, expected) in rows {
        assert_eq!(busy_lock_report(verb, &error, scope), expected, "{name}");
    }
    for count in [1, 2] {
        let guards: Vec<_> = (0..count).map(|i| LockRecord {
            start: None, pid: 77 + i, host: "build-7".into(), key: "guard".into(), since: 1_763_000_000,
        }).collect();
        let path = PathBuf::from("/r/.git/wuji/locks/folders.lock");
        let errors = [
            LockError::Held { path: path.clone(), holder: holder(), removed_guards: guards.clone() },
            LockError::TakeoverInProgress { path: path.clone(), holder: holder(), removed_guards: guards.clone() },
            LockError::Contended { path, removed_guards: guards },
        ];
        let held_lines = [
            "the lock /r/.git/wuji/locks/folders.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 (unix seconds); nothing set aside",
            "a takeover of the lock is in progress: /r/.git/wuji/locks/folders.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 (unix seconds); nothing set aside",
            "the lock /r/.git/wuji/locks/folders.lock kept changing hands; nothing set aside",
        ];
        for (error, held_line) in errors.iter().zip(held_lines) {
            let mut expected: Vec<_> = (0..count).map(|i| format!("removed the dead takeover guard of pid {} on build-7 for op guard since 1763000000 (unix seconds)", 77 + i)).collect();
            expected.push(held_line.to_string());
            let report = busy_lock_report("folder", error, NOTHING_SET_ASIDE);
            assert_eq!(report.exit, ExitCode::Busy, "{error:?}");
            assert_eq!(report.lines, expected, "{error:?}");
        }
    }
}
