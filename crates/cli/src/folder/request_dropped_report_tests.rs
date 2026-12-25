// codechi:test zit
//! request_dropped_report: the kept ref named from the kept leaves, branch, snapshot or both, in the line and the
//! `dropped` object, each leaf not kept null.

use std::path::Path;

use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid};

use super::request_dropped_report;
use verbs::report::{ExitCode, OutValue, Report};

const ROOT: &str = "refs/wuji/dropped/core/task/op-1";
const BRANCH: &str = "refs/wuji/dropped/core/task/op-1/branch";
const SNAPSHOT: &str = "refs/wuji/dropped/core/task/op-1/snapshot";

fn expected(line: &str, presence: &str, branch: OutValue, snapshot: OutValue) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "dropped".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "nothing more for this request; its kept refs go only by ccwuji sweep --ref <full ref name>".to_string(),
        fields: vec![
            ("path".to_string(), OutValue::Text("/w/task".to_string())),
            ("zone".to_string(), OutValue::Text("core".to_string())),
            ("request".to_string(), OutValue::Text("task".to_string())),
            ("presence".to_string(), OutValue::Text(presence.to_string())),
            (
                "dropped".to_string(),
                OutValue::Object(vec![
                    ("ref".to_string(), OutValue::Text(ROOT.to_string())),
                    ("branch".to_string(), branch),
                    ("snapshot".to_string(), snapshot),
                ]),
            ),
        ],
    }
}

#[test]
fn request_dropped_report_names_what_was_kept() {
    let text = |name: &str| OutValue::Text(name.to_string());
    let record = ListedRecord::Folder(FolderRecord {
        kind: FolderKind::Request,
        zone: "core".to_string(),
        request: Some("task".to_string()),
        base: Oid::parse(&"e".repeat(40)).expect("a valid oid"),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: None,
    });
    let rows = [
        (
            true,
            Some(BRANCH),
            None,
            expected(
                "dropped core/task: its folder is removed and its work kept at refs/wuji/dropped/core/task/op-1/ \
                 (branch)",
                "present",
                text(BRANCH),
                OutValue::Null,
            ),
        ),
        (
            true,
            None,
            Some(SNAPSHOT),
            expected(
                "dropped core/task: its folder is removed and its work kept at refs/wuji/dropped/core/task/op-1/ \
                 (snapshot)",
                "present",
                OutValue::Null,
                text(SNAPSHOT),
            ),
        ),
        (
            false,
            Some(BRANCH),
            Some(SNAPSHOT),
            expected(
                "dropped core/task: its folder is removed and its work kept at refs/wuji/dropped/core/task/op-1/ \
                 (branch, snapshot)",
                "gone",
                text(BRANCH),
                text(SNAPSHOT),
            ),
        ),
    ];
    for (present, branch, snapshot, report) in rows {
        assert_eq!(
            request_dropped_report(Path::new("/w/task"), &record, present, branch, snapshot),
            report,
            "{branch:?} {snapshot:?}"
        );
    }
}

#[test]
fn a_checkout_dropped_names_its_kept_refs() {
    let text = |value: &str| OutValue::Text(value.to_string());
    let record = ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/fix/a".to_string(),
        parent: "refs/heads/topic".to_string(),
        base: Oid::parse(&"e".repeat(40)).expect("a valid oid"),
        paths: vec!["src".to_string()],
        actor: "ann".to_string(),
    });
    let snapshot = "refs/wuji/kept/fix/a/op-1/snapshot";
    assert_eq!(
        request_dropped_report(Path::new("/w/a"), &record, true, None, Some(snapshot)),
        Report {
            verb: "folder".to_string(),
            exit: ExitCode::Done,
            outcome: "dropped".to_string(),
            lines: vec![
                "dropped fix/a: its folder is removed and its work kept at refs/wuji/kept/fix/a/op-1/ (snapshot)"
                    .to_string()
            ],
            owner: None,
            next: "nothing more for this checkout; its kept refs go only by ccwuji sweep --ref <full ref name>"
                .to_string(),
            fields: vec![
                ("path".to_string(), text("/w/a")),
                ("branch".to_string(), text("fix/a")),
                ("parent".to_string(), text("topic")),
                ("presence".to_string(), text("present")),
                (
                    "dropped".to_string(),
                    OutValue::Object(vec![
                        ("ref".to_string(), text("refs/wuji/kept/fix/a/op-1")),
                        ("branch".to_string(), OutValue::Null),
                        ("snapshot".to_string(), text(snapshot)),
                    ]),
                ),
            ],
        }
    );
}
