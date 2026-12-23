// codechi:test rit
//! unsaved_attempts: unlisted and false attempt folders named in k order by folder; a folderless attempt and the
//! excepted k are never named.

use std::path::PathBuf;

use wuji_types::Oid;

use super::unsaved_attempts;
use super::Attempt;

fn attempt(k: u32, folder: Option<&str>) -> Attempt {
    Attempt {
        k,
        branch: format!("refs/heads/try/z/r/{k}"),
        tip: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        folder: folder.map(PathBuf::from),
    }
}

#[test]
fn every_saved_attempt_leaves_nothing() {
    let attempts = vec![attempt(1, Some("/t/try-1")), attempt(2, None)];
    assert_eq!(unsaved_attempts(&attempts, &[(2, true), (1, true)], None), Vec::<PathBuf>::new());
}

#[test]
fn unlisted_and_false_attempts_are_named_in_k_order() {
    let attempts = vec![attempt(3, Some("/t/try-3")), attempt(1, Some("/t/try-1")), attempt(2, Some("/t/try-2"))];
    assert_eq!(
        unsaved_attempts(&attempts, &[(2, true), (3, false)], None),
        vec![PathBuf::from("/t/try-1"), PathBuf::from("/t/try-3")]
    );
}

#[test]
fn a_folderless_attempt_is_never_named() {
    let attempts = vec![attempt(1, None), attempt(2, Some("/t/try-2"))];
    let cases: &[&[(u32, bool)]] = &[&[], &[(1, false)]];
    let results: Vec<_> = cases.iter().map(|saved| unsaved_attempts(&attempts, saved, None)).collect();
    assert_eq!(results, vec![vec![PathBuf::from("/t/try-2")], vec![PathBuf::from("/t/try-2")]]);
}

#[test]
fn the_excepted_attempt_is_never_named() {
    let attempts = vec![attempt(1, Some("/t/try-1")), attempt(2, Some("/t/try-2"))];
    assert_eq!(unsaved_attempts(&attempts, &[(2, false)], Some(2)), vec![PathBuf::from("/t/try-1")]);
}

#[test]
fn an_entry_for_another_attempt_does_not_save_this_one() {
    let attempts = vec![attempt(1, Some("/t/try-1"))];
    assert_eq!(unsaved_attempts(&attempts, &[(2, true)], None), vec![PathBuf::from("/t/try-1")]);
}

#[test]
fn no_attempts_leave_nothing() {
    assert_eq!(unsaved_attempts(&[], &[], None), Vec::<PathBuf>::new());
}
