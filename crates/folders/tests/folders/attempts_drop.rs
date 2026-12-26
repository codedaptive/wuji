// codechi:test zit
use super::attempt_support::{trysnap_ref, try_ref, worktrees, Attempts, REQ_REF};
use super::maintenance_support::{edit_volume, gone_values, records, values_from, worktree, ACTOR};
use crate::support::write;
use folders::record::record_path;
use wuji_types::{FolderError, Oid, OpPhase, OpResult, RefMove};
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitRefs};

const ALL_SAVED: &[(u32, bool)] = &[(1, true), (2, true), (3, true)];
const TWO_SAVED: &[(u32, bool)] = &[(1, true), (2, true)];

fn deleted(refname: &str, old: &Oid) -> RefMove {
    RefMove { refname: refname.into(), old: Some(old.clone()), new: Oid::parse(&"0".repeat(40)).unwrap() }
}

fn assert_attempts_gone(a: &Attempts) {
    for k in 1..=3 {
        assert!(a.f.files.entry(&a.folder(k)).unwrap().is_none(), "try-{k}");
        assert_eq!(a.f.git.read_ref(&try_ref(k)).unwrap(), None, "try {k}");
    }
    assert_eq!(worktrees(a.f.git).len(), 2, "the main worktree and the request folder");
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
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head.clone()));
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
    a.f.git.worktree_remove(&a.folder(3), false).unwrap();
    assert_eq!(a.drop_attempts_set_aside(TWO_SAVED).unwrap(), vec![1, 2, 3]);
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
    write(&a.f, &a.folder(3), "kit/zone/untracked", b"must survive\n");
    let start = records(&a.f).len();
    match a.drop_attempts_set_aside(ALL_SAVED) {
        Err(FolderError::MoveRefused { path, paths }) => {
            assert_eq!(path, a.folder(3));
            assert_eq!(paths, vec![PathBuf::from("kit/zone/untracked")]);
        }
        other => panic!("expected MoveRefused, got {other:?}"),
    }
    for k in 1..=2 { assert!(a.f.files.entry(&a.folder(k)).unwrap().is_none()); }
    let untracked = a.folder(3).join("kit/zone/untracked");
    assert_eq!(a.f.files.read(&untracked).unwrap().unwrap(), b"must survive\n");
    for k in 1..=3 { assert_eq!(a.f.git.read_ref(&try_ref(k)).unwrap(), Some(head.clone()), "try {k}"); }
    let ops = records(&a.f);
    let ops = &ops[start..];
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0].phase, OpPhase::Intent);
    assert_eq!(ops[1].phase, OpPhase::Failed);
    assert_eq!(ops[0].op_id, ops[1].op_id);
    assert_eq!(ops[1].kind, "folder-drop-attempts");
    assert!(matches!(&ops[1].result, Some(OpResult::StepRefused { why }) if !why.is_empty()), "{:?}", ops[1].result);
    a.f.files.remove_file(&untracked).unwrap();
    assert_eq!(a.drop_attempts_set_aside(ALL_SAVED).unwrap(), vec![1, 2, 3]);
    assert_attempts_gone(&a);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head));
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
    assert!(a.f.files.entry(&a.folder(3)).unwrap().is_some());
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
    assert!(a.f.files.entry(&a.request).unwrap().is_none());
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), None);
}

#[test]
fn a_gone_attempt_is_torn_down_with_its_absence_evidence_in_the_op() {
    let a = Attempts::with(1);
    let folder = a.folder(1);
    a.f.files.set_volume(&a.f.top, 42);
    edit_volume(&a.f, &record_path(&worktree(a.f.git, &try_ref(1)).admin_dir.unwrap()), 0, Some(42));
    a.f.files.remove_tree(&folder).unwrap();
    let start = records(&a.f).len();
    assert_eq!(a.drop_attempts_set_aside(&[(1, true)]).unwrap(), vec![1]);
    assert_attempts_gone(&a);
    let evidence = gone_values(&a.f.files.realpath_forgiving(&folder), 42);
    assert_eq!(values_from(&a.f, start), [evidence.clone(), evidence]);
}
