//! push_lock_report: a held or contended op log lock says the push may have run; a bad zone name is refused with
//! nothing run.

use std::path::PathBuf;

use oplog::{LockError, LockRecord};

use super::push_lock_report;
use crate::report::{ExitCode, OutValue, Report};

fn holder() -> LockRecord {
    LockRecord { pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 }
}

#[test]
fn a_busy_lock_says_the_push_may_have_run_and_a_bad_name_ran_nothing() {
    let rows = [
        (
            "held",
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
                             since 1763100000 (unix seconds); the push may have run; a repeat settles its intent"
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
        ),
        (
            "contended",
            LockError::Contended { path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"), removed_guards: Vec::new() },
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec!["the lock /r/.git/wuji/locks/oplog.lock kept changing hands; the push may have run; a \
                             repeat settles its intent"
                    .to_string()],
                owner: None,
                next: "repeat the same command later".to_string(),
                fields: Vec::new(),
            },
        ),
        (
            "bad name",
            LockError::BadName("../x".to_string()),
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec!["the zone \"../x\" cannot name a lock file; nothing ran".to_string()],
                owner: Some("the zones in the Wuji config".to_string()),
                next: "name zones with letters, digits, '-', '_' and '.', not starting with '.'".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(push_lock_report("publish", &error), expected, "{name}");
    }
}
