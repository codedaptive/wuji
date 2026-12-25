// codechi:test rit
//! oplog_report: the op log's own lock held is busy naming the holder, never the op log's text; any other op log
//! refusal is a failure with the op log's text.
//! Unit tests: the errors are built as data; lock::lock_report, report::failure_report and oplog's Display are pure.

use std::path::PathBuf;

use wuji_types::{LockError, LockRecord, OplogError};

use super::oplog_report;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn an_op_log_refusal_is_reported_by_its_kind() {
    let held = OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    });
    let not_open = OplogError::NotOpen { op_id: "op-7".to_string() };
    let rows = vec![
        (
            "held",
            held,
            Report {
                verb: "join".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec!["the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 \
                             since 1763100000 (unix seconds); nothing ran"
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
            "not open",
            not_open,
            Report {
                verb: "join".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec!["cannot close op op-7: it has no open intent in the op log (never written, or already \
                             closed); nothing was written; in wuji/oplog.jsonl, find the intent line that no later \
                             done or failed line closes and use its op_id"
                    .to_string()],
                owner: None,
                next: "repeat the same command".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    for (name, error, expected) in rows {
        let report = oplog_report("join", &error);
        assert_eq!(report, expected, "{name}");
        if matches!(error, OplogError::Lock(_)) {
            assert!(!format!("{report:?}").contains(&format!("{error}")), "{name}: the op log's text is not printed");
        }
    }
}
