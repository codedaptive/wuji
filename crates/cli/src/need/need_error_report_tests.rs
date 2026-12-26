// codechi:test rit

use std::path::PathBuf;

use wuji_types::{FolderError, LockError, LockRecord, OplogError, PlanError};

use super::need_error_report;
use verbs::report::{ExitCode, Holder, OutValue, Report};

fn refused(line: &str, next: &str) -> Report {
    Report {
        verb: "need".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line.to_string()],
        owner: Some("this request".to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn a_plan_refusal_is_refused_with_the_plan_reason() {
    let error = FolderError::Plan(PlanError { reason: "sparse path \"../x\" has a bad component".to_string() });
    assert_eq!(
        need_error_report(&error, Holder::Request),
        refused("sparse path \"../x\" has a bad component", "ccwuji need <a path inside the repository>"),
    );
    assert_eq!(
        need_error_report(&error, Holder::Checkout),
        Report {
            owner: Some("this checkout".to_string()),
            ..refused("sparse path \"../x\" has a bad component", "ccwuji need <a path inside the repository>")
        },
    );
}

#[test]
fn a_folder_removed_before_checkout_is_refused() {
    let report = need_error_report(&FolderError::RemovedMeanwhile { folder: PathBuf::from("/work/red-one") }, Holder::Request);
    assert_eq!((report.verb.as_str(), report.exit, report.outcome.as_str()), ("need", ExitCode::Refused, "refused"));
    assert_eq!(report.lines, ["/work/red-one: the folder was removed before this run's checkout; nothing changed"]);
    assert_eq!(report.next, "nothing to do: the folder is gone; ccwuji disk lists the folders that stand");
}

#[test]
fn a_folder_without_a_record_is_refused_naming_the_folder_and_why() {
    let error = FolderError::NotAFolder {
        path: PathBuf::from("/work/red-one"),
        reason: "a worktree with no Wuji folder record".to_string(),
    };
    assert_eq!(
        need_error_report(&error, Holder::Request),
        refused(
            "/work/red-one is not a Wuji folder: a worktree with no Wuji folder record",
            "ask the zone coordinator for a new request folder",
        ),
    );
    assert_eq!(
        need_error_report(&error, Holder::Checkout),
        Report {
            owner: Some("this checkout".to_string()),
            ..refused(
                "/work/red-one is not a Wuji folder: a worktree with no Wuji folder record",
                "make the checkout again with ccwuji folder new",
            )
        },
    );
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder() {
    let oplog = OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            start: None,
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    });
    let shown = oplog.to_string();
    let report = need_error_report(&FolderError::Oplog(oplog), Holder::Request);
    assert_eq!((report.verb.as_str(), report.exit, report.outcome.as_str()), ("need", ExitCode::Busy, "busy"));
    assert_eq!(report.owner.as_deref(), Some("pid 4242 on build-7"));
    assert_eq!(report.next, "repeat the same command later");
    assert_eq!(
        report.fields,
        vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
        ]
    );
    assert!(!format!("{report:?}").contains(&shown), "{report:?}");
}
