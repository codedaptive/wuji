// codechi:test rit
//! drop_attempts_set_aside in a throwaway repository: saved attempts drop, unsaved attempt folders are refused,
//! folderless attempts drop without a saved entry, and a drop after remake_orphans goes through. The raced drop runs
//! in a test child (drop_attempts_shimmed_child) with instrument's git shim first on its PATH.
use super::attempt_support::{trysnap_ref, try_ref, worktrees, Attempts, REQ_REF};
use super::maintenance_support::{caller, records, ACTOR};
use crate::support::{run, write};
use folders::FolderError;
use gitio::Oid;
use oplog::{OpPhase, OpResult, RefMove};
use std::{fs, path::PathBuf};

const ALL_SAVED: &[(u32, bool)] = &[(1, true), (2, true), (3, true)];
const TWO_SAVED: &[(u32, bool)] = &[(1, true), (2, true)];

fn deleted(refname: &str, old: &Oid) -> RefMove {
    RefMove { refname: refname.into(), old: Some(old.clone()), new: Oid::parse(&"0".repeat(40)).unwrap() }
}

fn assert_attempts_gone(a: &Attempts) {
    for k in 1..=3 {
        assert!(!a.folder(k).exists(), "try-{k}");
        assert_eq!(a.f.git.read_ref(&try_ref(k)).unwrap(), None, "try {k}");
    }
    assert_eq!(worktrees(&a.f.git).len(), 2, "the main worktree and the request folder");
}

#[test]
fn drop_of_3_saved_attempts_removes_every_folder_and_branch_in_one_op_and_a_repeat_returns_empty_and_logs_nothing() {
    let a = Attempts::with(3);
    a.trysnaps(3);
    let tip = a.commit_in(2);
    let head = a.f.head.clone();
    let start = records(&a.f).len();
    assert_eq!(a.drop_attempts_set_aside(ALL_SAVED).unwrap(), vec![1, 2, 3]);
    assert_attempts_gone(&a);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head.clone()), "the request branch does not move");
    for k in 1..=3 { assert_eq!(a.f.git.read_ref(&trysnap_ref(k)).unwrap(), Some(head.clone()), "trysnap {k}"); }
    let ops = records(&a.f);
    let ops = &ops[start..];
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0].phase, OpPhase::Intent);
    assert_eq!(ops[0].result, None);
    assert_eq!(ops[1].phase, OpPhase::Done);
    assert_eq!(ops[1].result, Some(OpResult::Moved));
    assert_eq!(ops[0].op_id, ops[1].op_id);
    for op in ops {
        assert_eq!(op.kind, "folder-drop-attempts");
        assert_eq!(op.actor, ACTOR);
        assert_eq!(op.key, format!("folders:drop-attempts:{REQ_REF}:{}", op.op_id));
        assert_eq!(op.reason, format!("drop 3 attempts of {REQ_REF}"));
        assert_eq!(op.moves, [deleted(&try_ref(1), &head), deleted(&try_ref(2), &tip), deleted(&try_ref(3), &head)]);
    }
    let before = a.state();
    assert_eq!(a.drop_attempts_set_aside(ALL_SAVED).unwrap(), Vec::<u32>::new());
    assert_eq!(a.state(), before);
}

#[test]
fn an_unsaved_attempt_folder_is_attempts_unsaved_and_a_folderless_attempt_goes_ahead_recording_its_tip() {
    let a = Attempts::with(3);
    a.trysnaps(3);
    let head = a.f.head.clone();
    let before = a.state();
    match a.drop_attempts_set_aside(TWO_SAVED) {
        Err(FolderError::AttemptsUnsaved { paths }) => assert_eq!(paths, vec![a.folder(3)]),
        other => panic!("expected AttemptsUnsaved, got {other:?}"),
    }
    assert_eq!(a.state(), before);
    run(&a.f.git, &["worktree", "unlock", a.folder(3).to_str().unwrap()]);
    run(&a.f.git, &["worktree", "remove", a.folder(3).to_str().unwrap()]);
    let dropped = a.drop_attempts_set_aside(TWO_SAVED);
    assert!(dropped.is_ok(), "expected attempts to be dropped, got {dropped:?}");
    assert_eq!(dropped.unwrap(), vec![1, 2, 3]);
    assert_attempts_gone(&a);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head.clone()));
    assert_eq!(a.f.git.read_ref(&trysnap_ref(3)).unwrap(), Some(head.clone()));
    let ops = records(&a.f);
    let last = ops.last().unwrap();
    assert_eq!(last.kind, "folder-drop-attempts");
    assert!(last.moves.contains(&deleted(&try_ref(3), &head)));
}

#[test]
fn an_untracked_file_is_move_refused_with_the_op_failed_step_refused_and_a_repeat_after_cleaning_finishes() {
    let a = Attempts::with(3);
    let head = a.f.head.clone();
    write(&a.folder(3), "kit/zone/untracked", b"must survive\n");
    let start = records(&a.f).len();
    match a.drop_attempts_set_aside(ALL_SAVED) {
        Err(FolderError::MoveRefused { path, paths }) => {
            assert_eq!(path, a.folder(3));
            assert_eq!(paths, vec![PathBuf::from("kit/zone/untracked")]);
        }
        other => panic!("expected MoveRefused, got {other:?}"),
    }
    assert!(!a.folder(1).exists(), "folders are removed in k order");
    assert!(!a.folder(2).exists());
    assert_eq!(fs::read(a.folder(3).join("kit/zone/untracked")).unwrap(), b"must survive\n");
    for k in 1..=3 { assert_eq!(a.f.git.read_ref(&try_ref(k)).unwrap(), Some(head.clone()), "try {k}"); }
    let ops = records(&a.f);
    let ops = &ops[start..];
    assert_eq!(ops.len(), 2, "the op's intent and its failed record");
    assert_eq!(ops[0].phase, OpPhase::Intent);
    assert_eq!(ops[1].phase, OpPhase::Failed);
    assert_eq!(ops[0].op_id, ops[1].op_id);
    assert_eq!(ops[1].kind, "folder-drop-attempts");
    assert!(matches!(&ops[1].result, Some(OpResult::StepRefused { why }) if !why.is_empty()), "{:?}", ops[1].result);
    fs::remove_file(a.folder(3).join("kit/zone/untracked")).unwrap();
    assert_eq!(a.drop_attempts_set_aside(ALL_SAVED).unwrap(), vec![1, 2, 3]);
    assert_attempts_gone(&a);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head));
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
fn a_try_branch_moved_after_the_removals_is_attempt_refs_left_and_a_repeat_on_fresh_refs_finishes() {
    use super::maintenance_support::{child, instrument};
    use crate::support::assert_child_passed;
    let a = Attempts::with(3);
    let head = a.f.head.clone();
    let next = child(&a.f, "try 3 raced");
    let (mut child, marker, _) = instrument(&a.f, "move-ref", &try_ref(3), &next, "attempts_drop::drop_attempts_shimmed_child");
    assert_child_passed(&child.env("WUJI_TEST_DIR", &a.dir).output().unwrap());
    assert_eq!(fs::read(marker).unwrap(), b"removed\n");
    for k in 1..=3 { assert!(!a.folder(k).exists(), "try-{k}"); }
    assert_eq!(a.f.git.read_ref(&try_ref(1)).unwrap(), Some(head.clone()));
    assert_eq!(a.f.git.read_ref(&try_ref(2)).unwrap(), Some(head.clone()));
    assert_eq!(a.f.git.read_ref(&try_ref(3)).unwrap(), Some(next));
    assert_eq!(a.drop_attempts_set_aside(ALL_SAVED).unwrap(), vec![1, 2, 3]);
    assert_attempts_gone(&a);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head));
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of a_try_branch_moved_after_the_removals_is_attempt_refs_left_and_a_repeat_on_fresh_refs_finishes"]
fn drop_attempts_shimmed_child() {
    use super::maintenance_support::{given, worker_git};
    use folders::plan::attempt_path;
    let (git, common) = worker_git();
    let dir = PathBuf::from(given("WUJI_TEST_DIR"));
    match caller(&git, &common, || folders::drop_attempts_set_aside(&git, "red", "one", ALL_SAVED, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)) {
        Err(FolderError::AttemptRefsLeft { moved, at, removed }) => {
            assert_eq!(moved, given("WUJI_TEST_REF"));
            assert_eq!(at, Some(Oid::parse(&given("WUJI_TEST_NEW")).unwrap()));
            assert_eq!(removed, vec![attempt_path(&dir, 1), attempt_path(&dir, 2), attempt_path(&dir, 3)]);
        }
        other => panic!("expected AttemptRefsLeft, got {other:?}"),
    }
}

#[test]
fn an_orphan_attempt_folder_is_orphan_attempt_naming_its_folder_with_nothing_touched() {
    let a = Attempts::with(3);
    a.orphan(3);
    let before = a.state();
    match a.drop_attempts_set_aside(ALL_SAVED) {
        Err(FolderError::OrphanAttempt { paths }) => assert_eq!(paths, vec![a.folder(3)]),
        other => panic!("expected OrphanAttempt, got {other:?}"),
    }
    assert_eq!(a.state(), before);
    assert!(a.folder(3).exists());
}

#[test]
fn after_remake_orphans_a_drop_with_every_attempt_saved_finishes_and_remove_goes_ahead() {
    let a = Attempts::with(3);
    let head = a.f.head.clone();
    a.trysnap(3, true);
    a.orphan(3);
    assert_eq!(a.remake().unwrap(), vec![a.folder(3)]);
    assert_eq!(a.drop_attempts_set_aside(ALL_SAVED).unwrap(), vec![1, 2, 3]);
    assert_attempts_gone(&a);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head));
    a.remove_request_set_aside().unwrap();
    assert!(!a.request.exists());
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), None);
}
