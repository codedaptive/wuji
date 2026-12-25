// codechi:test zut

use wuji_types::{FolderKind, FolderRecord, MarkedRecord, OpPhase, OpRecord, RefMove, RestartZone};

use super::restart_repeat_guard::restart_repeat_guard;
use crate::test_ref_pairs::oid;

#[test]
fn restart_repeat_guard_reads_the_log_only_for_a_possible_repeat() {
    let start = oid(&"b".repeat(40));
    let old = oid(&"a".repeat(40));
    let existing = FolderRecord {
        kind: FolderKind::Zone, zone: "core".into(), request: None, base: start.clone(),
        work_order_paths: vec![], needed_paths: vec![], parent: None,
    };
    let changed = FolderRecord { work_order_paths: vec!["src".into()], ..existing.clone() };
    let done = |key: &str, remote: Option<&str>| MarkedRecord {
        record: OpRecord {
            op_id: "one".into(), key: key.into(), kind: "folder-restart".into(),
            actor: "operator".into(), reason: String::new(), at: 1, phase: OpPhase::Done, result: None,
            moves: vec![RefMove { refname: "refs/heads/zone/core".into(), old: None, new: start.clone() }],
        },
        values: vec![],
        remote: remote.map(str::to_owned),
    };
    for (case, key, head, record, clear, log, expected) in [
        ("explicit key", Some("key"), &start, &existing, true, None, Ok(None)),
        ("different tip", None, &old, &existing, true, None, Ok(None)),
        ("changed paths", None, &start, &changed, true, None, Ok(None)),
        ("merge", None, &start, &existing, false, None, Ok(None)),
        ("repeat", None, &start, &existing, true, Some(Ok(vec![done("again", None)])), Ok(Some("again".into()))),
        (
            "remote done newer", None, &start, &existing, true,
            Some(Ok(vec![done("local", None), done("remote", Some("origin"))])), Ok(Some("local".into())),
        ),
        ("no match", None, &start, &existing, true, Some(Ok(vec![])), Ok(None)),
        ("read error", None, &start, &existing, true, Some(Err("unreadable")), Err("unreadable")),
    ] {
        let request = RestartZone {
            zone: "core", start: &start, origin_branch: "trunk", paths: &[], actor: "operator",
            key, protected: &[], receipts: &|_| true,
        };
        let result = restart_repeat_guard(
            &request, Some(head), record, &existing, clear, "refs/heads/zone/core",
            || log.unwrap_or_else(|| panic!("unexpected log read: {case}")),
        );
        assert_eq!(result, expected, "{case}");
    }
}
