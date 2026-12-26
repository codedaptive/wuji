use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;

pub fn worktree_remove_of_a_linked_subfolder_is_refused<G, K, W>(
    make: impl Fn() -> (G, K, W),
    link: impl Fn(&K, &Path, &Path),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, keep, write) = make();
    let id = checkout(&g);
    let linked = g.repo().join("linked");
    g.worktree_add(&linked, &id, Some("topic")).unwrap();
    write("linked/sub/file", b"keep");
    let door = g.repo().join("door");
    link(&keep, g.repo(), &door);
    let sub = door.join("linked").join("sub");

    let error = g.worktree_remove(&sub, true).unwrap_err();
    assert_eq!(error.code, Some(128));
    assert_eq!(error.stderr, format!("fatal: '{}' is not a working tree", sub.display()));
    assert!(g.worktree_list().unwrap().iter().any(|copy| copy.path == linked));
}
