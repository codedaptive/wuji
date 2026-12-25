use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;
use wuji_types::TreeEntryKind::{self, ExecutableFile, File};
use wuji_types::{FolderMoveOutcome, Oid};

pub fn folder_move_writes_a_mode_only_change<G, K, W>(
    make: impl Fn() -> (G, K, W),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
    place: impl Fn(&K, &Path, TreeEntryKind, &[u8]),
    runnable: impl Fn(&K, &Path) -> bool,
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let mut failures = Vec::new();
    for untracked in [false, true] {
        let (g, keep, _write) = make();
        let old = checkout(&g);
        let new = if untracked {
            place(&keep, &g.repo().join("x"), File, b"x\n");
            typed(&g, &[("a", File, b"base\n"), ("x", ExecutableFile, b"x\n")])
        } else {
            typed(&g, &[("a", ExecutableFile, b"base\n")])
        };
        let (label, expected, index) = if untracked {
            ("untracked mode mismatch", FolderMoveOutcome::Refused(vec!["x".into()]), g.tree_of(&old).unwrap())
        } else {
            ("tracked mode change", FolderMoveOutcome::Moved, new.clone())
        };
        let actual = g.folder_move_with_receipts(g.repo(), &old, &new, &|_| false).unwrap();
        if actual != expected {
            failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
        let actual_index = g.index_tree(g.repo()).unwrap();
        if actual_index != index {
            failures.push(format!("{label}: expected index {index:?}, got {actual_index:?}"));
        }
        if !untracked && !runnable(&keep, &g.repo().join("a")) {
            failures.push(format!("{label}: a is not executable"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
