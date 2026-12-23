use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;

pub fn worktree_remove_of_a_gone_folder_drops_its_entry<G, K, W>(
    make: impl Fn() -> (G, K, W),
    gone: impl Fn(&K, &Path),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, keep, _write) = make();
    let id = checkout(&g);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    gone(&keep, &path);
    g.worktree_remove(&path, false).unwrap();
    let remaining = g.worktree_list().unwrap();
    assert_eq!(remaining.len(), 1);
    assert!(remaining.iter().all(|copy| copy.path != path));
}
