// codechi:test zut

use wuji_types::{Oid, RefMove, Worktree};

use super::restart_zone_waiting::{restart_plan, standing_folder};
use super::RestartZone;
use crate::test_ref_pairs::oid;
use crate::{FolderError, FolderKind, FolderRecord, UnsavedCounts};

fn old() -> Oid {
    oid(&"a".repeat(40))
}

fn folder(zone: &str, kind: FolderKind) -> (Worktree, FolderRecord) {
    let entry = Worktree {
        path: format!("/w/{zone}").into(),
        branch: Some(format!("refs/heads/zone/{zone}")),
        head: Some(old()),
        ..Worktree::default()
    };
    let record = FolderRecord {
        kind,
        zone: zone.into(),
        request: None,
        base: oid(&"b".repeat(40)),
        work_order_paths: vec!["old".into()],
        needed_paths: vec!["extra".into()],
        parent: None,
    };
    (entry, record)
}

fn request(start: &Oid) -> RestartZone<'_> {
    RestartZone {
        zone: "core",
        start,
        origin_branch: "trunk",
        paths: &[],
        actor: "operator",
        key: Some("again"),
        protected: &[],
        receipts: &|_| false,
    }
}

#[test]
fn an_open_request_or_attempt_blocks_the_zone_even_after_its_standing_folder() {
    for (kind, expected) in [
        (FolderKind::Request, "has an open request folder"),
        (FolderKind::Attempt(2), "has an attempt folder"),
    ] {
        let folders = [folder("core", FolderKind::Zone), folder("core", kind)];
        let error = standing_folder("core", &folders).unwrap_err();
        assert!(matches!(&error, FolderError::Plan(e) if e.reason.contains(expected)), "{expected}: {error:?}");
    }
}

#[test]
fn tracked_or_untracked_work_refuses_the_restart() {
    let (entry, record) = folder("core", FolderKind::Zone);
    for unsaved in [UnsavedCounts { tracked: 1, untracked: 0 }, UnsavedCounts { tracked: 0, untracked: 1 }] {
        let result = restart_plan(|| ("restart-id".into(), 123), &request(&record.base), &entry, &record, unsaved, true);
        assert!(matches!(result, Err(FolderError::NotSaved { path }) if path == entry.path));
    }
}

#[test]
fn a_commit_outside_the_configured_origin_refuses_the_restart() {
    let (entry, record) = folder("core", FolderKind::Zone);
    let error = restart_plan(|| ("restart-id".into(), 123), &request(&record.base), &entry, &record, UnsavedCounts::default(), false).unwrap_err();
    assert!(matches!(error, FolderError::Plan(e) if e.reason.contains("not contained in refs/heads/trunk")));
}

#[test]
fn one_restart_keeps_the_actual_tip_and_moves_the_checked_out_branch_and_record_together() {
    let folders = [folder("other", FolderKind::Request), folder("core", FolderKind::Zone)];
    let (entry, existing) = standing_folder("core", &folders).unwrap();
    let new = oid(&"c".repeat(40));
    let paths = ["src/core".into(), "Cargo.toml".into()];
    let restart = RestartZone { paths: &paths, ..request(&new) };
    let (op, record) = restart_plan(|| ("restart-id".into(), 123), &restart, entry, existing, UnsavedCounts::default(), true).unwrap();
    assert_eq!(op.kind, "folder-restart");
    assert_eq!(op.actor, "operator");
    assert_eq!(op.key, "again");
    assert_eq!(
        op.moves,
        [
            RefMove { refname: format!("refs/wuji/dropped/zone/core/{}", op.op_id), old: None, new: old() },
            RefMove { refname: "refs/heads/zone/core".into(), old: Some(old()), new: new.clone() },
        ]
    );
    let head = op.moves.iter().find(|m| Some(&m.refname) == entry.branch.as_ref()).unwrap();
    assert_eq!(head.old, entry.head);
    assert_eq!(head.new, record.base);
    assert_eq!(record.base, new);
    assert_eq!(record.work_order_paths, ["Cargo.toml", "src/core"]);
    assert!(record.needed_paths.is_empty());
}
