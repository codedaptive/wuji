// codechi:test rit
//! Removal after a rewritten zone, with receipt paths excluded from the joined decision.
use super::attempt_support::worktrees;
use super::maintenance_support::{caller, observe, Removal, ACTOR, BRANCH};
use crate::support::{run, write};
use folders::{FolderError, Removed};
use std::{fs, path::Path};

fn rewritten(missing: bool, rewrite_line: bool) -> Removal {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"request line\n");
    write(&m.folder, "kit/zone/receipts/result", b"request receipt\n");
    if missing { write(&m.folder, "kit/zone/only-request", b"request only\n"); }
    run(&m.local, &["add", "-A"]);
    run(&m.local, &["commit", "-m", "request work"]);
    let joined = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    run(&m.f.git, &["update-ref", "refs/heads/zone/red", joined.as_str()]);
    write(&m.f.repo.path, "kit/zone/file", b"request line\n");
    write(&m.f.repo.path, "kit/zone/receipts/result", b"request receipt\n");
    run(&m.f.git, &["add", "-A", "--", "kit/zone"]);
    run(&m.f.git, &["commit", "-m", "rewritten zone"]);
    write(&m.f.repo.path, "kit/zone/receipts/result", b"later receipt\n");
    if rewrite_line { write(&m.f.repo.path, "kit/zone/file", b"rewritten line\n"); }
    run(&m.f.git, &["add", "-A", "--", "kit/zone"]);
    run(&m.f.git, &["commit", "-m", "later zone work"]);
    let zone = m.f.git.rev_parse("HEAD").unwrap().unwrap();
    run(&m.f.git, &["update-ref", "refs/heads/zone/red", zone.as_str()]);
    let request = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    let base = run(&m.f.git, &["merge-base", zone.as_str(), request.as_str()]);
    assert_eq!(std::str::from_utf8(&base).unwrap().trim(), m.f.head.as_str());
    m
}

fn remove_set_aside(m: &Removal) -> Result<(Removed, Vec<folders::SetAside>), FolderError> {
    caller(&m.f.git, &m.f.common, || folders::remove_set_aside(&m.f.git, &m.folder, true, &[], None,
        &|p: &Path| p.starts_with("kit/zone/receipts"), ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT))
}

#[test]
fn rewritten_zone_with_replaced_receipt_removes_present_or_gone_request() {
    for gone in [false, true] {
        let m = rewritten(false, false);
        if gone { fs::remove_dir_all(&m.folder).unwrap(); }
        let (removed, aside) = remove_set_aside(&m).unwrap();
        if gone { assert!(matches!(removed, Removed::Gone { .. }), "gone={gone}"); }
        else { assert_eq!(removed, Removed::Present, "gone={gone}"); }
        assert!(!m.folder.exists(), "gone={gone}");
        assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None, "gone={gone}");
        assert!(!m.f.git.worktree_list().unwrap().iter().any(|w| w.path == m.folder));
        assert!(folders::finish_set_aside(&aside).is_empty());
    }
}

#[test]
fn rewritten_zone_refuses_when_request_line_was_replaced() {
    let m = rewritten(false, true);
    let before = observe(&m);
    let before_worktrees = worktrees(&m.f.git);
    assert!(matches!(remove_set_aside(&m), Err(FolderError::NotJoined { .. })));
    assert_eq!(observe(&m), before);
    assert_eq!(worktrees(&m.f.git), before_worktrees);
}

#[test]
fn rewritten_zone_refuses_when_request_file_is_missing() {
    let m = rewritten(true, false);
    let before = observe(&m);
    let before_worktrees = worktrees(&m.f.git);
    assert!(matches!(remove_set_aside(&m), Err(FolderError::NotJoined { .. })));
    assert_eq!(observe(&m), before);
    assert_eq!(worktrees(&m.f.git), before_worktrees);
}
