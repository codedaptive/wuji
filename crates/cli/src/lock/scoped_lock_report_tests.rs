// codechi:test rit
//! scoped_lock_report: a held or contended lock is lock_report's busy report with "; nothing ran" scoped to the
//! caller's words and the holder fields kept; a line without that ending (an unknown host's failure) is unchanged.
//! Unit tests: lock::lock_report and report::failure_report are pure and used directly.

use std::path::PathBuf;

use wuji_types::{LockError, LockRecord};

use super::scoped_lock_report;
use crate::report::{ExitCode, OutValue};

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
fn a_lock_refusal_is_scoped_to_what_did_not_run() {
    let host_unknown = LockError::HostUnknown("no hostname".to_string());
    let host_unknown_line = host_unknown.to_string();
    let rows = vec![
        (
            "held",
            LockError::Held { path: PathBuf::from("/r/a.lock"), holder: holder(), removed_guards: Vec::new() },
            ExitCode::Busy,
            "the lock /r/a.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 (unix seconds); \
             the step did not run"
                .to_string(),
            Some("pid 4242 on build-7"),
            holder_fields(),
            None,
        ),
        (
            "contended",
            LockError::Contended { path: PathBuf::from("/r/a.lock"), removed_guards: Vec::new() },
            ExitCode::Busy,
            "the lock /r/a.lock kept changing hands; the step did not run".to_string(),
            None,
            Vec::new(),
            None,
        ),
        (
            "host unknown",
            host_unknown,
            ExitCode::Failure,
            host_unknown_line,
            None,
            Vec::new(),
            Some(("failed", "repeat the same command")),
        ),
    ];
    for (name, error, exit, line, owner, fields, outcome_next) in rows {
        let report = scoped_lock_report("join", &error, "the step did not run");
        assert_eq!(report.verb, "join", "{name}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.lines, vec![line], "{name}");
        assert_eq!(report.owner.as_deref(), owner, "{name}");
        assert_eq!(report.fields, fields, "{name}");
        if let Some((outcome, next)) = outcome_next {
            assert_eq!(report.outcome, outcome, "{name}");
            assert_eq!(report.next, next, "{name}");
        }
    }
}
