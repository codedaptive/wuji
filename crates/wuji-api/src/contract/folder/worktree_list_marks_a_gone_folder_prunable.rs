use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;

pub fn worktree_list_marks_a_gone_folder_prunable<G, K, W>(
    make: impl Fn() -> (G, K, W),
    gone: impl Fn(&K, &Path),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, keep, write) = make();
    let id = checkout(&g);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    for prunable in [false, true] {
        if prunable {
            gone(&keep, &path);
        }
        let entries = g.worktree_list().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries.iter().find(|e| e.path == path).unwrap().prunable, prunable);
        assert!(!entries.iter().find(|e| e.path == g.repo()).unwrap().prunable);
    }
    let nested = g.repo().join("nested");
    let zeta = nested.join("zeta");
    g.worktree_add(&zeta, &id, Some("zeta")).unwrap();
    gone(&keep, &nested);
    write("nested", b"x");
    let entries = g.worktree_list().unwrap();
    assert!(entries.iter().find(|e| e.path == zeta).unwrap().prunable, "parent is a plain file");
}
