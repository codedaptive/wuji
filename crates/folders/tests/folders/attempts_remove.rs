// codechi:test rit
//! remove_set_aside of a request folder against its attempts in a throwaway repository: the AttemptsRemain cases
//! src/remove/attempts_refusal.rs's header names, an orphan attempt folder left (remove_set_aside refuses until
//! remake_orphans and keep_set_aside or drop_attempts_set_aside clear it; attempts_keep.rs and attempts_drop.rs cover
//! that), and remove_set_aside of an attempt folder itself.
use super::attempt_support::{try_ref, Attempts, REQ_REF};
use super::maintenance_support::{caller, removed_finished, ACTOR, ORIGIN};
use crate::support::run;
use folders::FolderError;

const HAND_MADE: &str = "refs/heads/try/red/one/01";

fn assert_attempts_remain(a: &Attempts, attempts: Vec<String>) {
    let before = a.state();
    match a.remove_request_set_aside() {
        Err(FolderError::AttemptsRemain { path, attempts: actual }) => {
            assert_eq!(path, a.request);
            assert_eq!(actual, attempts);
        }
        other => panic!("expected AttemptsRemain, got {other:?}"),
    }
    assert_eq!(a.state(), before);
    assert!(a.request.exists());
}

fn assert_removed(a: &Attempts) {
    assert!(!a.request.exists());
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), None);
}

#[test]
fn an_attempt_branch_left_with_no_folder_is_attempts_remain_naming_it_with_nothing_changed() {
    let a = Attempts::with(1);
    run(&a.f.git, &["worktree", "unlock", a.folder(1).to_str().unwrap()]);
    run(&a.f.git, &["worktree", "remove", a.folder(1).to_str().unwrap()]);
    assert_attempts_remain(&a, vec![try_ref(1)]);
}

#[test]
fn an_attempt_folder_left_on_its_branch_is_attempts_remain_naming_the_branch_with_nothing_changed() {
    let a = Attempts::with(1);
    assert_attempts_remain(&a, vec![try_ref(1)]);
    assert!(a.folder(1).exists());
}

#[test]
fn only_a_hand_made_try_ref_that_is_not_an_attempt_lets_remove_go_ahead_and_leaves_that_ref() {
    let a = Attempts::new();
    run(&a.f.git, &["update-ref", HAND_MADE, a.f.head.as_str()]);
    a.remove_request_set_aside().unwrap();
    assert_removed(&a);
    assert_eq!(a.f.git.read_ref(HAND_MADE).unwrap(), Some(a.f.head.clone()));
}

#[test]
fn after_keep_remove_goes_ahead() {
    let a = Attempts::with(3);
    let head = a.f.head.clone();
    assert_eq!(a.keep_set_aside(&a.f.git, 2, &[(1, true), (3, true)]).unwrap(), (head.clone(), head));
    a.remove_request_set_aside().unwrap();
    assert_removed(&a);
}

#[test]
fn after_drop_attempts_remove_goes_ahead() {
    let a = Attempts::with(3);
    assert_eq!(a.drop_attempts_set_aside(&[(1, true), (2, true), (3, true)]).unwrap(), vec![1, 2, 3]);
    a.remove_request_set_aside().unwrap();
    assert_removed(&a);
}

#[test]
fn an_orphan_attempt_folder_left_is_attempts_remain_naming_its_path() {
    let a = Attempts::with(1);
    a.orphan(1);
    assert_attempts_remain(&a, vec![a.folder(1).display().to_string()]);
    assert!(a.folder(1).exists());
}

#[test]
fn remove_of_an_attempt_folder_is_attempt_folder_with_nothing_changed() {
    let a = Attempts::with(1);
    let before = a.state();
    let removed = caller(&a.f.git, &a.f.common, || {
        folders::remove_set_aside(&a.f.git, &a.folder(1), true, &[], None, &|_: &std::path::Path| false, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)
    });
    match removed_finished(removed) {
        Err(FolderError::AttemptFolder { path, k }) => assert_eq!((path, k), (a.folder(1), 1)),
        other => panic!("expected AttemptFolder, got {other:?}"),
    }
    assert_eq!(a.state(), before);
    assert!(a.folder(1).exists());
}
