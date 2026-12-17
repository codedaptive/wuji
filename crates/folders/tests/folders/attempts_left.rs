// codechi:test rit
//! Attempts remaining for a request, read without changing the repository.
use super::attempt_support::{try_ref, Attempts};
use crate::support::run;

fn assert_left(a: &Attempts, expected: Vec<String>) {
    let before = a.state();
    assert_eq!(folders::attempts_left(&a.f.git, "red", "one").unwrap(), expected);
    assert_eq!(a.state(), before);
}

#[test]
fn none() {
    assert_left(&Attempts::new(), vec![]);
}

#[test]
fn folder_on_branch() {
    assert_left(&Attempts::with(1), vec![try_ref(1)]);
}

#[test]
fn branch_without_folder() {
    let a = Attempts::with(1);
    run(&a.f.git, &["worktree", "unlock", a.folder(1).to_str().unwrap()]);
    run(&a.f.git, &["worktree", "remove", a.folder(1).to_str().unwrap()]);
    assert_left(&a, vec![try_ref(1)]);
}

#[test]
fn orphan_folder() {
    let a = Attempts::with(1);
    a.orphan(1);
    assert_left(&a, vec![a.folder(1).display().to_string()]);
}

#[test]
fn noncanonical_try_ref() {
    let a = Attempts::new();
    run(&a.f.git, &["update-ref", "refs/heads/try/red/one/01", a.f.head.as_str()]);
    assert_left(&a, vec![]);
}
