// codechi:test zit
use super::attempt_support::{trysnap_ref, try_ref, worktrees, Attempts, REQ_REF};
use super::maintenance_support::{child, edit_volume, gone_values, records, values_from, worktree, ACTOR};
use crate::support::{set_ref, write};
use folders::record::record_path;
use wuji_types::{FolderError, Oid, OpPhase, OpResult, RefMove};
use wuji_api::{FileSystem, GitRefs};

const ALL_SAVED: &[(u32, bool)] = &[(1, true), (3, true)];

fn zero() -> Oid { Oid::parse(&"0".repeat(40)).unwrap() }
fn mv(refname: &str, old: &Oid, new: &Oid) -> RefMove {
    RefMove { refname: refname.into(), old: Some(old.clone()), new: new.clone() }
}

fn assert_keep_op(a: &Attempts, start: usize, tip: &Oid, moves: &[RefMove]) {
    let ops = records(&a.f);
    let ops = &ops[start..];
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0].phase, OpPhase::Intent);
    assert_eq!(ops[0].result, None);
    assert_eq!(ops[1].phase, OpPhase::Done);
    assert_eq!(ops[1].result, Some(OpResult::Moved));
    assert_eq!(ops[0].op_id, ops[1].op_id);
    for op in ops {
        assert_eq!(op.kind, "folder-keep");
        assert_eq!(op.actor, ACTOR);
        assert_eq!(op.key, format!("folders:keep:{REQ_REF}@{tip}"));
        assert_eq!(op.reason, format!("keep {tip} on {REQ_REF}"));
        assert_eq!(op.moves, moves);
    }
}

fn assert_attempts_gone(a: &Attempts) {
    for k in 1..=3 {
        assert!(a.f.files.entry(&a.folder(k)).unwrap().is_none(), "try-{k}");
        assert_eq!(a.f.git.read_ref(&try_ref(k)).unwrap(), None, "try {k}");
    }
    assert_eq!(worktrees(a.f.git).len(), 2, "the main worktree and the request folder");
}

#[test]
fn keep_2_of_3_saved_moves_the_request_to_try_2_clears_every_attempt_in_one_op_keeps_trysnaps_and_a_repeat_is_missing() {
    let a = Attempts::with(3);
    a.trysnaps(3);
    let tip = a.commit_in(2);
    let head = a.f.head.clone();
    let start = records(&a.f).len();
    assert_eq!(a.keep_set_aside(a.f.git, 2, ALL_SAVED).unwrap(), (head.clone(), tip.clone()));
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(tip.clone()));
    assert_attempts_gone(&a);
    for k in 1..=3 { assert_eq!(a.f.git.read_ref(&trysnap_ref(k)).unwrap(), Some(head.clone()), "trysnap {k}"); }
    assert_keep_op(&a, start, &tip, &[
        mv(REQ_REF, &head, &tip), mv(&try_ref(1), &head, &zero()), mv(&try_ref(2), &tip, &zero()), mv(&try_ref(3), &head, &zero()),
    ]);
    let before = a.state();
    match a.keep_set_aside(a.f.git, 2, ALL_SAVED) {
        Err(FolderError::AttemptMissing { branch }) => assert_eq!(branch, "try/red/one/2"),
        other => panic!("expected AttemptMissing, got {other:?}"),
    }
    assert_eq!(a.state(), before);
}

#[test]
fn an_unsaved_dropped_attempt_is_attempts_unsaved_naming_its_folder_with_nothing_changed() {
    let a = Attempts::with(3);
    let before = a.state();
    for saved in [&[(1, true)][..], &[(1, true), (3, false)][..]] {
        match a.keep_set_aside(a.f.git, 2, saved) {
            Err(FolderError::AttemptsUnsaved { paths }) => assert_eq!(paths, vec![a.folder(3)], "{saved:?}"),
            other => panic!("expected AttemptsUnsaved, got {other:?}"),
        }
        assert_eq!(a.state(), before, "{saved:?}");
    }
}

#[test]
fn a_request_branch_moved_on_is_request_moved_on_with_nothing_changed() {
    let a = Attempts::with(3);
    set_ref(a.f.git, REQ_REF, Some(&a.f.head), &child(&a.f, "request moves on"));
    let before = a.state();
    match a.keep_set_aside(a.f.git, 2, ALL_SAVED) {
        Err(FolderError::RequestMovedOn { branch, attempt }) => {
            assert_eq!(branch, "req/red/one");
            assert_eq!(attempt, "try/red/one/2");
        }
        other => panic!("expected RequestMovedOn, got {other:?}"),
    }
    assert_eq!(a.state(), before);
}

#[test]
fn an_untracked_file_is_move_refused_with_the_op_failed_step_refused_and_a_repeat_after_cleaning_finishes() {
    let a = Attempts::with(3);
    let head = a.f.head.clone();
    write(&a.f, &a.folder(3), "kit/zone/untracked", b"must survive\n");
    let start = records(&a.f).len();
    match a.keep_set_aside(a.f.git, 2, ALL_SAVED) {
        Err(FolderError::MoveRefused { path, paths }) => {
            assert_eq!(path, a.folder(3));
            assert_eq!(paths, vec![std::path::PathBuf::from("kit/zone/untracked")]);
        }
        other => panic!("expected MoveRefused, got {other:?}"),
    }
    assert!(a.f.files.entry(&a.folder(1)).unwrap().is_none());
    assert!(a.f.files.entry(&a.folder(2)).unwrap().is_some());
    let untracked = a.folder(3).join("kit/zone/untracked");
    assert_eq!(a.f.files.read(&untracked).unwrap().unwrap(), b"must survive\n");
    for k in 1..=3 { assert_eq!(a.f.git.read_ref(&try_ref(k)).unwrap(), Some(head.clone()), "try {k}"); }
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head.clone()));
    let ops = records(&a.f);
    let ops = &ops[start..];
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0].phase, OpPhase::Intent);
    assert_eq!(ops[1].phase, OpPhase::Failed);
    assert_eq!(ops[0].op_id, ops[1].op_id);
    assert_eq!(ops[1].kind, "folder-keep");
    assert!(matches!(&ops[1].result, Some(OpResult::StepRefused { why }) if !why.is_empty()), "{:?}", ops[1].result);
    a.f.files.remove_file(&untracked).unwrap();
    assert_eq!(a.keep_set_aside(a.f.git, 2, ALL_SAVED).unwrap(), (head.clone(), head.clone()));
    assert_attempts_gone(&a);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head));
}

#[test]
fn an_orphan_attempt_folder_is_orphan_attempt_naming_its_folder_with_nothing_touched() {
    let a = Attempts::with(3);
    a.orphan(3);
    let before = a.state();
    match a.keep_set_aside(a.f.git, 2, ALL_SAVED) {
        Err(FolderError::OrphanAttempt { paths }) => assert_eq!(paths, vec![a.folder(3)]),
        other => panic!("expected OrphanAttempt, got {other:?}"),
    }
    assert_eq!(a.state(), before);
    assert!(a.f.files.entry(&a.folder(3)).unwrap().is_some());
}

#[test]
fn keep_of_an_orphan_k_is_attempt_missing_with_nothing_touched() {
    let a = Attempts::with(3);
    a.orphan(2);
    let before = a.state();
    match a.keep_set_aside(a.f.git, 2, ALL_SAVED) {
        Err(FolderError::AttemptMissing { branch }) => assert_eq!(branch, "try/red/one/2"),
        other => panic!("expected AttemptMissing, got {other:?}"),
    }
    assert_eq!(a.state(), before);
    assert!(a.f.files.entry(&a.folder(2)).unwrap().is_some());
}

#[test]
fn after_remake_orphans_keep_of_another_attempt_with_every_dropped_one_saved_finishes_and_remove_goes_ahead() {
    let a = Attempts::with(3);
    let head = a.f.head.clone();
    a.trysnap(3, true);
    a.orphan(3);
    assert_eq!(a.remake().unwrap(), vec![a.folder(3)]);
    assert_eq!(a.keep_set_aside(a.f.git, 2, ALL_SAVED).unwrap(), (head.clone(), head.clone()));
    assert_attempts_gone(&a);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(head));
    a.remove_request_set_aside().unwrap();
    assert!(a.f.files.entry(&a.request).unwrap().is_none());
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), None);
}

#[test]
fn a_gone_dropped_attempt_is_torn_down_with_its_absence_evidence_in_the_op() {
    let a = Attempts::with(2);
    let folder = a.folder(1);
    a.f.files.set_volume(&a.f.top, 42);
    for k in 1..=2 {
        edit_volume(&a.f, &record_path(&worktree(a.f.git, &try_ref(k)).admin_dir.unwrap()), 0, Some(42));
    }
    a.f.files.remove_tree(&folder).unwrap();
    let start = records(&a.f).len();
    let head = a.f.head.clone();
    assert_eq!(a.keep_set_aside(a.f.git, 2, &[(1, true)]).unwrap(), (head.clone(), head));
    assert_attempts_gone(&a);
    let values = values_from(&a.f, start);
    assert_eq!(values.len(), 2);
    for written in values { assert_eq!(written[..5], gone_values(&a.f.files.realpath_forgiving(&folder), 42)); }
}

#[test]
fn keeping_the_same_tip_again_after_new_attempts_runs_under_a_key_with_its_own_op_id() {
    let a = Attempts::with(2);
    let head = a.f.head.clone();
    a.keep_set_aside(a.f.git, 2, &[(1, true)]).unwrap();
    a.make(2).unwrap();
    let start = records(&a.f).len();
    assert_eq!(a.keep_set_aside(a.f.git, 2, &[(1, true)]).unwrap(), (head.clone(), head.clone()));
    assert_attempts_gone(&a);
    let ops = records(&a.f);
    let ops = &ops[start..];
    assert_eq!(ops.iter().map(|op| op.phase).collect::<Vec<_>>(), [OpPhase::Intent, OpPhase::Done]);
    for op in ops { assert_eq!(op.key, format!("folders:keep:{REQ_REF}@{head}:{}", op.op_id)); }
}
