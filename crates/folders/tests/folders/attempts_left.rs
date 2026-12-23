// codechi:test zit
use super::attempt_support::{try_ref, Attempts};
use crate::support::set_ref;

fn assert_left(a: &Attempts, expected: Vec<String>) {
    let before = a.state();
    assert_eq!(folders::attempts_left(a.f.git, "red", "one").unwrap(), expected);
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
    let a = Attempts::new();
    set_ref(a.f.git, &try_ref(1), None, &a.f.head);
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
    set_ref(a.f.git, "refs/heads/try/red/one/01", None, &a.f.head);
    assert_left(&a, vec![]);
}
