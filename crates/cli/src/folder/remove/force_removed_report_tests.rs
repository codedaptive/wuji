// codechi:test zut
use std::path::Path;

use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid};

use super::force_removed_report;
use verbs::report::OutValue::{Null, Object, Text};
use verbs::report::{ExitCode, Report};

#[test]
fn force_removed_report_names_the_kept_work_for_requests_and_zones() {
    let request = FolderRecord {
        kind: FolderKind::Request,
        zone: "core".into(),
        request: Some("task".into()),
        base: Oid::parse(&"e".repeat(40)).unwrap(),
        work_order_paths: vec![],
        needed_paths: vec![],
        parent: Some("zone/core".into()),
    };
    let zone = FolderRecord { kind: FolderKind::Zone, request: None, parent: None, ..request.clone() };
    let (request, zone) = (ListedRecord::Folder(request), ListedRecord::Folder(zone));
    let branch = "refs/wuji/dropped/core/task/op-1/branch";
    let snapshot = "refs/wuji/dropped/core/task/op-1/snapshot";
    let zone_branch = "refs/wuji/dropped/zone/core/op-1/branch";
    let root = "refs/wuji/dropped/core/task/op-1";
    let line = "removed /w/work by --force: its work is kept at refs/wuji/dropped/core/task/op-1";
    let task = || Text("task".into());
    for (record, present, b, s, name, presence, line, root, kept_branch, kept_snapshot) in [
        (&request, true, Some(branch), None, task(), "present", line, root, Text(branch.into()), Null),
        (&request, false, None, Some(snapshot), task(), "gone", line, root, Null, Text(snapshot.into())),
        (
            &request, true, Some(branch), Some(snapshot), task(), "present", line, root,
            Text(branch.into()), Text(snapshot.into()),
        ),
        (
            &zone, true, Some(zone_branch), None, Null, "present",
            "removed /w/work by --force: its work is kept at refs/wuji/dropped/zone/core/op-1",
            "refs/wuji/dropped/zone/core/op-1", Text(zone_branch.into()), Null,
        ),
    ] {
        assert_eq!(
            force_removed_report(Path::new("/w/work"), record, present, b, s),
            Report {
                verb: "folder".into(),
                exit: ExitCode::Done,
                outcome: "removed".into(),
                lines: vec![line.into()],
                owner: None,
                next: "nothing more for this folder; its kept refs go only by ccwuji sweep --ref <full ref name>".into(),
                fields: vec![
                    ("path".into(), Text("/w/work".into())),
                    ("zone".into(), Text("core".into())),
                    ("request".into(), name),
                    ("presence".into(), Text(presence.into())),
                    ("dropped".into(), Object(vec![
                        ("ref".into(), Text(root.into())),
                        ("branch".into(), kept_branch),
                        ("snapshot".into(), kept_snapshot),
                    ])),
                ],
            },
            "{b:?} {s:?}"
        );
    }
}

#[test]
fn a_checkout_removed_by_force_names_its_kept_refs() {
    let record = ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/fix/a".to_string(),
        parent: "refs/heads/topic".to_string(),
        base: Oid::parse(&"e".repeat(40)).expect("a valid oid"),
        paths: vec!["src".to_string()],
        actor: "ann".to_string(),
    });
    let branch = "refs/wuji/kept/fix/a/op-1/branch";
    let snapshot = "refs/wuji/kept/fix/a/op-1/snapshot";
    assert_eq!(
        force_removed_report(Path::new("/w/a"), &record, true, Some(branch), Some(snapshot)),
        Report {
            verb: "folder".into(),
            exit: ExitCode::Done,
            outcome: "removed".into(),
            lines: vec!["removed /w/a by --force: its work is kept at refs/wuji/kept/fix/a/op-1".into()],
            owner: None,
            next: "nothing more for this folder; its kept refs go only by ccwuji sweep --ref <full ref name>".into(),
            fields: vec![
                ("path".into(), Text("/w/a".into())),
                ("branch".into(), Text("fix/a".into())),
                ("parent".into(), Text("topic".into())),
                ("presence".into(), Text("present".into())),
                ("dropped".into(), Object(vec![
                    ("ref".into(), Text("refs/wuji/kept/fix/a/op-1".into())),
                    ("branch".into(), Text(branch.into())),
                    ("snapshot".into(), Text(snapshot.into())),
                ])),
            ],
        }
    );
}
